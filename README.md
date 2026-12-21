<h3 align="center">
Open Prime Agent (OPA): A Self-Improving RLM Harness
</h3>

<p align="center">
  <a href="#install">Documentation</a>
</p>

Open Prime Agent (OPA) is an open-source coding and research agent for general and long-running work. It is designed around two core abstractions:

- The **Recursive Language Model (RLM)** treats context as variables (*prompt-as-a-variable*) and tools like recursive subagents as function calls (*programmatic tool /sub-agent calling*) inside a persistent REPL.
- The **Continual Harness** stores supplemental prompts, memories, skill descriptions, and reusable subagent specifications as durable state that Open Prime Agent can refine through small, evidence-backed updates, local to the session by default.

## Origin & Philosophy

This repository is an independent, standalone build derived from the open-source [PrimeIntellect-ai/prime-agent](https://github.com/PrimeIntellect-ai/prime-agent) project (released under the MIT License; see [Citation](#citation) for the original research paper).

An autonomous coding agent runs with your user permissions inside your repositories, shell, and local environment. Because of that trust boundary, this version is intentionally disconnected from any third-party observability or vendor control plane: outbound network traffic should be strictly limited to the model providers and tools you explicitly configure.

- **No remote telemetry or analytics:** outbound analytics endpoints are disabled; no usage events are sent to third-party backends.
- **No trace sharing or background uploads:** `/traces`, trace-sharing prompts, and background session-trace uploads are disabled.
- **No upstream auto-updaters or remote catalog polling:** background fetches of external model/plugin catalogs and upstream release channels are disabled; updates happen explicitly from your local checkout (`.\install.ps1`, `./install-rust.sh`, or `make install`).
- **Explicit, local-first control:** you build and run the binary directly from source you can inspect and audit, connecting only to the LLM providers and MCP servers you choose via `/login` and local configuration.

## Install

Install directly from this repository checkout (builds locally with Cargo and installs into `~/.local` without downloading upstream binaries):

```bash
./install-rust.sh
# or: make install
```

On Windows, install from PowerShell inside the repository checkout:

```powershell
.\install.ps1
```

Use `--skip-build` / `-SkipBuild` to reuse an existing `target/release/prime-agent` build. Remote upstream auto-updates and telemetry are disabled in this standalone build.

## Why Open Prime Agent (OPA)

Open Prime Agent combines a persistent Python control environment with durable harness state, so useful working context and reusable operating patterns can outlive a single chat window.

- **Everything is programmatic:** a persistent Python REPL is the built-in model tool; file operations, shell commands, tool use, subagents, and context management happen through code.
- **Subagents are built in:** `rlm.spawn(...)` spawns real child agents for parallel or background work and returns their results programmatically.
- **The harness can improve:** `/refine` reviews the current trajectory and can apply small, evidence-backed updates to supplemental harness state. It never rewrites the immutable base system prompt, and recorded snapshots support rollback.
- **Skills can be executable:** Python skills in your user configuration are imported into the kernel; repository skills provide Markdown instructions without automatic code execution.
- **Sessions run in the background:** daemon-backed agents keep running when the terminal disconnects and can be reattached later.
- **Agents communicate directly:** running agents can exchange messages and orchestrate one another without routing everything through the user.
- **Long tasks keep moving:** automatic compaction, persistent goals, heartbeats, schedules, autonomous mode, and retained subagents preserve progress across turns and terminal sessions.

## Getting Started

Start Open Prime Agent (OPA) from the repository or directory you want it to work in (`prime-agent` is also installed as a compatibility alias):

```bash
cd /path/to/project
opa
```

On first launch, run `/login` to choose a subscription or API-key provider. Open Prime Agent works in the current directory and can run commands and modify files there. Use a disposable clone, clean worktree, or another checkpoint you can inspect and restore.

> [!WARNING]
> Open Prime Agent executes model-generated Python and project commands with your user permissions. Its worker and kernel processes improve lifecycle isolation and recovery; they are **not** a security sandbox. Review changes and use trusted repositories, instructions, and skills only. Run untrusted code or instructions in an external sandbox or restricted environment.

Useful commands:

```bash
opa agents                   # Browse running, idle, and saved sessions
opa attach <agent>           # Reattach to a running session
opa --resume [path|id]       # Browse sessions or resume one directly
opa status                   # Inspect background service state
opa doctor [--fix]           # Inspect or repair background services
opa update --rollback        # Restore the previous local install
opa shutdown [--force]       # Stop every agent, worker, and background service
```

## Built for Long-Running Work
Open Prime Agent is built for long-running work, especially for evaluations in research. These features are available in the TUI, and when run autonomously.

- **Continual Harness:** `/refine` can persist focused, reviewable lessons as supplemental prompts, memories, reusable skill descriptions, or subagent specifications, with recorded refinement history. It does not replace packaging and reviewing new executable skills.
- **Direct agent-to-agent communication:** running agents and retained subagents can discover one another, exchange messages, and steer active work.
- **Daemon-backed continuity:** active sessions, Python REPL state, schedules, and subagents keep running when the terminal detaches and can be reattached later.
- **Heartbeats and schedules:** `/heartbeat`, `rlm_heartbeat`, and `opa schedule` can re-enter a session periodically or at a specific time.
- **Persistent goals:** `/goal` keeps an objective and its progress active across turns until it is completed, paused, or cleared.
- **Bounded autonomous mode:** `/autonomous` continues within configured turn, token, and time budgets and can run user-defined quality gates. A passed gate checks only what that gate verifies; reaching a limit does not imply task success.

## Contributing

Start with a GitHub Discussion for [general questions](https://github.com/SantoroNicola-dev/open-prime-agent/discussions/categories/general), [bug reports](https://github.com/SantoroNicola-dev/open-prime-agent/discussions/categories/bug-reports), and [feature requests](https://github.com/SantoroNicola-dev/open-prime-agent/discussions/categories/feature-requests). Maintainers promote accepted work into Issues, and pull requests are reviewed from maintainers and vouched contributors.

## License

Open Prime Agent (OPA) is fully open source and released under the [MIT License](LICENSE).