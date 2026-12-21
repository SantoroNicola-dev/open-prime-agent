//! The remote plugins-catalog snapshot source for resolution: the validated last-good
//! disk cache the fetch lane writes, else the packaged bundled snapshot, else nothing.
//! Read-only and fail-closed; the snapshot must belong to THIS catalog url and public
//! scope and serves at ANY age (last-good).

use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::catalog_schema::{parse_plugins_catalog, PluginsCatalog};
use pa_models::cache::PUBLIC_SCOPE;
use pa_models::fetch::MCP_SERVICE_CATALOG_URL;

/// The validated last-good disk cache the fetch lane writes; the plugins
/// side only reads it.
pub const PLUGINS_CACHE_FILE: &str = "mcp-service-catalog.v2.json";

/// The snapshot envelope the fetch lane writes atomically: `url`, `scope`, `fetchedAt`, and the
/// catalog document as `payload`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotEnvelope {
    url: String,
    scope: String,
    fetched_at: f64,
    payload: serde_json::Value,
}

/// The validated catalog inside one snapshot file, when the file is a well-formed snapshot of THIS
/// catalog: the url and scope must match and the payload must parse.
fn snapshot_catalog(bytes: &[u8]) -> Option<PluginsCatalog> {
    if MCP_SERVICE_CATALOG_URL.trim().is_empty() {
        return None;
    }
    let envelope: SnapshotEnvelope = serde_json::from_slice(bytes).ok()?;
    if envelope.url != MCP_SERVICE_CATALOG_URL
        || envelope.scope != PUBLIC_SCOPE
        || !envelope.fetched_at.is_finite()
    {
        return None;
    }
    let payload = serde_json::to_vec(&envelope.payload).ok()?;
    parse_plugins_catalog(&payload).ok()
}

/// The cache file candidates in TS order: the primary path inside the agent dir first, then the
/// historical locations beside the agent files and in the intermediate `catalog/` directory.
fn cache_candidates(agent_dir: &Path) -> Vec<PathBuf> {
    let mut candidates = vec![agent_dir.join(PLUGINS_CACHE_FILE)];
    if let Some(parent) = agent_dir.parent() {
        candidates.push(parent.join(PLUGINS_CACHE_FILE));
        candidates.push(parent.join("catalog").join(PLUGINS_CACHE_FILE));
    }
    candidates
}

/// Read the best available remote snapshot (the validated disk cache, then the bundled asset).
/// Every parse error yields `None`.
pub fn remote_plugins_snapshot(agent_dir: &Path) -> Option<PluginsCatalog> {
    cache_plugins_snapshot(agent_dir).or_else(bundled_plugins_snapshot)
}

/// The validated last-good disk cache: The packaged bundle is deliberately NOT part of this read.
fn cache_plugins_snapshot(agent_dir: &Path) -> Option<PluginsCatalog> {
    for path in cache_candidates(agent_dir) {
        if let Ok(bytes) = std::fs::read(&path) {
            if let Some(catalog) = snapshot_catalog(&bytes) {
                return Some(catalog);
            }
            // An unusable candidate falls through to the next one.
        }
    }
    None
}

/// The packaged bundled snapshot (`PI_PACKAGE_DIR` override included): the build-time asset the
/// packer ships beside the executable, read through the fetch lane's asset reader.
pub fn bundled_plugins_snapshot() -> Option<PluginsCatalog> {
    let assets = pa_models::bundled::BundledAssets::at_package_root();
    let raw = assets.read_mcp_services()?;
    parse_plugins_catalog(raw.as_bytes()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real shipped catalog fixture (the same payload the fetch lane
    /// caches), wrapped in the fetch lane's snapshot envelope.
    fn snapshot_file(entries: &serde_json::Value) -> Vec<u8> {
        let snapshot = serde_json::json!({
            "url": MCP_SERVICE_CATALOG_URL,
            "scope": PUBLIC_SCOPE,
            "fetchedAt": 1_790_082_036_135_u64,
            "etag": "W/\"abc\"",
            "payload": {
                "version": 2,
                "counts": { "total": 1 },
                "entries": entries.clone(),
            }
        });
        serde_json::to_vec(&snapshot).expect("serialize snapshot")
    }

    fn cache_only_entry() -> serde_json::Value {
        serde_json::json!({
            "server": "cache-only", "service": "cache-only", "label": "Cache Only",
            "url": "https://cache-only.example/mcp", "aliases": [],
            "transport": { "type": "http", "url": "https://cache-only.example/mcp" },
            "auth": { "strategy": "oauth", "clientRegistration": "dynamic" },
            "setup": { "status": "ready" },
            "verification": { "status": "unverified" },
            "legacyBuiltin": false, "provenance": [{ "source": "prime" }]
        })
    }

    /// When remote catalog URL is disabled (empty), disk snapshots are ignored
    /// so stale upstream caches never serve over bundled assets.
    #[test]
    fn disabled_remote_catalog_ignores_disk_snapshots() {
        let bytes = snapshot_file(&serde_json::json!([cache_only_entry()]));
        assert!(snapshot_catalog(&bytes).is_none());
        let dir = tempfile::tempdir().expect("tempdir");
        let agent = dir.path().join("agent");
        std::fs::create_dir_all(&agent).expect("agent dir");
        std::fs::write(agent.join(PLUGINS_CACHE_FILE), &bytes).expect("write snapshot");
        assert!(cache_plugins_snapshot(&agent).is_none());
    }
}
