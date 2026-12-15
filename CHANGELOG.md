## v11.19.0 (2026-12-15)
- Review known tasks with `aid show <id> --summary --brief` and recover the request with `--context`.
- Read seven status fields with `--json --brief` without collecting events, reports or a live diff.
- Locate test counts, source references and possible failures with `--output --focus tests|locations|failures`.
- Update the bundled guide and generated project instructions with compact review examples.


## v11.18.2 (2026-12-13)
- Wait for verification before reporting success on standard runs and accepting task artifacts.
- Keep caller-owned task receipts separate from worker settlement and respect stops during verification.
- Follow explicit batch fallback chains and report the final attempt when waiting for a batch.
- Prevent duplicate retries in busy workgroups and preserve task IDs when dependencies are skipped.
- Keep queue time separate from worker execution limits and recover failed launches without blocking peers.
- Resume interrupted Codex mirror adoption while preserving conflicting state files.
- Keep links and anchors intact in project guidance and avoid conflicting Codex instructions on read-only runs.
- Reduce queue polling costs and avoid loading expanded prompts for worker checks and model advice.
- Stream event history for waiting prompts and worker activity checks.


## v11.18.1 (2026-12-13)
- Adopt new Codex state files when the mirror is idle and preserve conflicting files.
- Keep a shared mirror lock through app-server shutdown and refuse adoption during active runs.
- Omit edit and empty-commit prompts from read-only Codex runs and scope staging to task changes.
- Shorten progress, audit and implementation guidance and link longer project notes on demand.


## v11.18.0 (2026-11-30)
- `[[api_route]]` accepts `ant_profile = "<name>"` as an alternative to `keychain_service`: Claude Code's `apiKeyHelper` runs `ant auth print-credentials --access-token --profile <name>` with `ANTHROPIC_CONFIG_DIR` pinned to the operator's ant config directory (`$ANTHROPIC_CONFIG_DIR`, else `~/.config/anthropic` under the operator home), so the route bills the organization the `ant auth login` profile belongs to. aid resolves `ant` to an absolute `PATH` entry and checks the profile exists before launch, never reads the token, and keeps the `apiKeySource=apiKeyHelper` init check. Exactly one of `keychain_service` or `ant_profile` is accepted; `keychain_account` requires `keychain_service`.


## v11.17.0 (2026-11-27)
- `[project] stage = "prototype" | "experimental" | "stable"` sets how strict audit reports are. Under `prototype` and `experimental`, the audit report instruction rates high only data loss or corruption, exposed credentials or a broken security boundary, and a change unable to do what it was made for (`prototype`) or a broken main path that worked before (`experimental`); other defects are follow-ups. Dispatched prompts for those stages end the project rules with one line on how much polish the stage expects. Unset and `stable` leave every prompt unchanged. The stage never changes whether audits, verification or `--rigor critical` gates run. `aid project show`, `aid hook session-start` and the generated CLAUDE.md block show the stage.
- A `.aid/project.toml` that fails to parse prints one warning naming the file and the parse message, without the offending line, instead of silently running without any project defaults. A linked worktree whose repository has no project config stays silent.


## v11.16.0 (2026-11-25)
- Audit reports rate every finding high, medium or low, with its trigger and the actor who reaches it. High means the change leaves the code worse than before it; a finding without a concrete trigger, whose actor already holds what it would gain, or that the code had before the change (including one the change reduces without removing) is low. Only a high finding that shows the audited version is worse than the one before it justifies FIX or BLOCK; medium and low findings are follow-ups.
- The install instructions pin aic v0.4.0, which rates L3 findings by impact and adds `aic challenge` to challenge an audit report's high findings before acting on them.


## v11.15.0 (2026-11-23)
- A task dispatched from a Claude Code session is pushed back into that session once it settles (after verify), so an idle session starts a new turn without a background `aid wait`. Only the worker running the task sends it, once, and the message carries the task id, outcome and agent, never the prompt or output. Tasks that settle another way (stop, reaper, waiting timeout) and tasks the session has not read are listed by `aid hook session-start` until `aid show` or `aid wait` reads them.
- Dispatched agents, verify commands and hooks no longer inherit `CLAUDE_CODE_MESSAGING_SOCKET` or `CLAUDE_CODE_MESSAGING_TOKEN`; aid removes both at startup and passes them only to its own task worker.
- agy: a live quota reading fetched after a refusal clears the refusal when it meters that model family itself and no window is full, so a stale "exhausted" marker no longer blocks a family with headroom. Outside budget routing, a replacement model prefers the requested model's vendor (a spent Gemini 4 Argon pin moves to Gemini 4 Neon before Claude Opus).
- Prompt trimming cuts a long partial line at a character boundary instead of panicking on multi-byte text.


## v11.14.1 (2026-11-15)
- Removed the project `.aid/state.toml` scoring: task completion no longer writes whole-agent success rates and a "best agent", dispatched prompts no longer carry a `[Project State]` block, and `aid project state` is gone. A leftover `.aid/state.toml` in existing repositories is still never staged or committed.


## v11.14.0 (2026-11-10)
- Foreground `aid run` and in-worker retries no longer wait forever on a settled task: a follower returns once no live worker holds the task's job spec, whatever its verify status, and a spec whose worker is dead ends the follower with an error. `aid run` and `aid wait` share this settlement check.
- Read-only tasks record a skipped verify instead of leaving it pending, and derive `Delivered` rather than `Unverified` when a verify command is configured, so `aid wait` reports a successful read-only audit as success.
- `aid advise` ranks metered API routes (spend budget or own key) below any usable prepaid route (subscription, account pool, per-model-family, or the native Claude CLI) with a fixed `metering` term. Models with a known zero price are exempt. Naming a metered route explicitly still dispatches and prints the usable prepaid routes.
- `aid advise` lists one agy candidate per served model family, pinned to the family's strongest served model, with headroom from that family's own pool and history from its observed models; agy's catalog now carries current model ids.


## v11.13.1 (2026-11-10)
- Cursor's `on-demand` usage window is a spend budget, not quota capacity: a capped on-demand budget no longer shows the route as DEGRADED or blocks a dated snapshot from releasing a hold. Spend state still arrives through billing evidence.
- Read-only dispatch treats Git's mount-boundary "not a git repository" message as a non-repository instead of failing the run.
- Stopping a misbilled or over-ceiling API route reaps the child instead of blocking for a full 3 s grace, and the idle watchdog reads already-ready output before declaring a task hung after a host stall.
- A background worker that is settling its own hang verdict is no longer reaped as wedged by a concurrent `aid wait`/`show`/`board`, so a HUNG → retry is no longer lost or orphaned; the exemption lasts 30 s after the verdict.


## v11.13.0 (2026-11-04)
- `--rigor critical` now fails a task when the audit verdict is `fail`. `inconclusive` and `error` keep the task DONE, and `aid show` states that the code received no audit verdict.
- `aid show <task-id> --start-commit` prints the commit recorded before the first attempt started, following `parent_task_id` to the root and refusing when it cannot resolve it.
- `--audit` and `--rigor critical` require aic 0.3.2 or newer, which reads its configuration from that commit, so a task's edits to repository content cannot change its own audit.


## v11.12.0 (2026-11-04)
- `aid show <task-id> --patch` prints the raw patch of everything a task delivered: all retry attempts, the whole repository, and committed, staged, unstaged and untracked changes. It fails rather than guessing when no recorded start exists or a path cannot be represented.
- The audit verdict now records aic's real result: `pass`, `fail`, `advisory`, `inconclusive` or `error`, instead of `fail` for every non-zero exit.
- `--audit` and `--rigor critical` identify aic by its help text and require version 0.3.1 or newer, so the unrelated crates.io package named `aic`, an older aic, or a hanging program is refused with a fix hint.
- The README and guide describe the default aic install and how to opt out.


## v11.11.0 (2026-11-03)
- `--audit` and `--rigor critical` are refused at dispatch when the `aic` binary is missing, instead of finishing with the audit silently skipped; an audit enabled only by the project default warns, and a critical task whose audit cannot run at settlement fails.
- Score evidence reports `harness: measured` only when the selected score is the Terminal-Bench one.
- A retry after an agent failure no longer inherits the original `on_done` hook and uses the running worker's environment and directory, like every other retry; `--context` paths are stored absolute so `aid retry` works from any directory.
- The reaper re-checks each process's start time before signalling, so a recycled PID is never signalled; feed refresh reaps its background shell; a silent first command doing CPU work is no longer killed by the first-token budget, with the activity probe held to the idle probe's cadence.
- agy: the degraded-quota warning names only the pool of the model actually dispatched; a quota continuation carries an explicit marker, keeps its pin in budget mode, excludes the refused pool, and re-selects another pool if its own runs out while waiting; `agy models` parsing accepts only model rows; the legacy marker-age inference is removed.


## v11.10.0 (2026-11-03)
- agy dispatches never land on a spent quota pool. agy meters three pools (Gemini 4 Argon, other Gemini models, Claude+GPT shared); every dispatch path (run, retry, cascade, quota continuation, self-heal, batch, best-of, held substitution, post-wait launch) now resolves a concrete model whose pool is not spent, using held markers, live probe windows and fresh untrusted refusals as one predicate. A run without `--model` previously went to agy's default Gemini 4 Argon while its weekly window was at 100%.
- agy refusals are recorded against the pool that refused, with the stated `Resets in` time, instead of holding the whole agent; quota continuation tries another unspent agy pool of the same or higher class before moving to another agent, and never stops silently.
- When every agy pool is spent, `--cascade` is walked; model self-heal excludes the model that failed; a replacement keeps the requested effort level (medium by default).
- The agy adapter always passes the checked model to `--model`; agy model candidates come from the served-model cache, and the static fallback table uses current model ids.
- A served-model list with no recognizable agy model falls back to the static model table instead of reading as every pool spent.


## v11.9.0 (2026-11-02)
- Add `aid run --network`: grants sandboxed agents network access. For Codex it adds `network = { enabled = true }` to the emitted `aid-write`/`aid-read-only` permission profile (fresh and resumed runs); filesystem roots, approval policy and user-config isolation are unchanged. Agents launched without an OS sandbox are unaffected.
- Caller-owned execution records `network` in the accepted policy; resubmitting an ID with a different `--network` value is refused with `id_conflict`. `aid capabilities --json` lists the new `agent_network` capability (protocol remains `aid.execution/1`).
- Codex app-server refusals are actionable: a missing state database names the real `CODEX_HOME` to initialize, and local state in the aid mirror is listed in full with the mirror and real paths and how to move it. Nothing is moved or adopted automatically.


## v11.8.0 (2026-10-29)
- Add caller-owned execution (`aid run --policy caller-owned --id ID --model M --json`, protocol `aid.execution/1`): exactly one execution of the given agent and model, with retries, cascades, model or route substitution, recovery children, judge, peer review, best-of, audit, hooks and nested dispatch refused or disabled.
- Add `aid capabilities --json` for machine-readable protocol version, capabilities and accepted policy; unsupported policies and flags are refused before launch.
- Add JSON settlement receipts to `aid wait --json`, `aid stop --json` and `aid show --json`, reporting task status and worker settlement separately with a persisted monotonic revision; `stop --json` also stops a terminal but unsettled worker or reports `unconfirmed` (exit 5).
- Repeated submission of the same task ID returns the existing task without relaunching; a different agent or model for that ID is refused with `id_conflict`.
- Pin `ps` start-time reads to UTC and the C locale so process identity checks match outside UTC on macOS.


## v11.7.2 (2026-10-29)
- Use shorthand Qwen completion fields so default and web builds pass strict Clippy checks.


## v11.7.1 (2026-10-29)
- Reduce duplicate code and simplify test setup.
- Share task event and completion construction, adapter text and metadata parsing, and enum string mappings.
- Remove obsolete test-only implementations and consolidate repeated regression cases while preserving their inputs and assertions.


## v11.7.0 (2026-10-23)
- Opening the store takes no write lock when the schema is current: the schema version is kept in `PRAGMA user_version` (now 3) and a current database runs no DDL, migration or UPDATE on open, so read commands such as `aid board` and `aid show` no longer wait behind a writer or fail with "database is locked"; an older database migrates once under an immediate transaction and unexpected migration errors are reported instead of ignored
- Launch transactions hold the database only for the status and parent check, the spawn, and the PID publication of the launched process; spec writing, directories, logs and command preparation happen before it, and a stopped task or a task whose parent was stopped never keeps a live worker or agent
- `aid clean` trims `full` and `provider_stdout` values over 4 KB from terminal tasks older than its retention window in short bounded batches (failed, stopped and skipped tasks keep provider output), and the same trimming runs at most once a day after a task settles; `aid clean --vacuum` compacts the database explicitly and refuses while tasks are active or free disk space is short. Trimmed events render with an "output trimmed" note; task-directory logs are not touched
- `aid board` applies its limit in SQL, `aid cost` and `aid stats` read only the completion events they need, and the API-route launch check reads only setup events through an index; a duplicate events index is dropped. `aid board` and `aid cost` no longer fail on a malformed payload in a row they do not display
- `cargo clippy -- -D warnings` passes again


## v11.6.1 (2026-10-23)
- `aid stop` signals a background worker only while its pid still runs `__run-task <task_id>`, checked before the first signal and again before SIGKILL escalation, so a pid reused after the worker exited is never signalled
- `ProcessGuard::wait_with_timeout` joins its timer before reading the outcome, so a timeout is no longer reported as a normal exit, and a failed `wait` no longer sends SIGKILL to the process group
- Background job files under `~/.aid/jobs` hold runtime state only (15 fields instead of 50); workers read every other setting from the task's saved dispatch arguments and the launch prompt from the task row. Job files written by earlier versions still load, so workers started before an upgrade can be waited on, stopped and reaped
- Internal code-quality work with no change to commands or flags: no crate-wide `dead_code` allowance, no source file over 300 lines, shared display and Git helpers, long orchestrators split into run-state phases, and tests that call production entry points instead of test-only shims; Git failure messages from the worktree live-state reader are trimmed like the other readers, and worktree GC passes a non-UTF-8 repository path to Git unchanged


## v11.6.0 (2026-10-22)
- Codex custom provider as a route: a task launched with a user-selected Codex custom provider records it as its own route (`codex-provider:<id>`); quota holds, advice and retry address that route instead of the ChatGPT plan, and a launch, retry or resume is refused when `config.toml` now selects a different route
- Bare `--verify` uses the project's declared verify command (auto-detection only when none is declared); every verify run persists started and finished events with command, directory, local HEAD, exit code and an output excerpt; NoOp is read only from the agent's final message
- Remote verify failures are classified from rbox's typed result (`rbox exec --result-file`, rbox 0.7.0 or later) when available, falling back to the text rule; a started-job line in the output always blocks an infrastructure classification
- `aid accept` and `aid gc --task` handle terminal tasks without a worktree (read-only and in-place runs): acceptance records no head or manifest, and collection touches no repository and reclaims only eligible fallback Cargo targets
- `aid agent failures [--agent] [--since] [--limit] [--json]` lists recorded unclassified-failure markers grouped by excerpt and masked by a fail-closed allowlist; it dispatches no agent and changes no hold. Pipe `--json` to `aid classify` for an advisory category
- `scripts/remote-test.sh` reports a connection lost after the remote job started as such, names `rbox log <box> <job>` when the job id is known, and keeps rbox's exit status
- The post-verify "dependencies weren't installed" hint fires only when an ecosystem with a separate install step is missing its install directory; Cargo- and Go-only worktrees never get it


## v11.5.0 (2026-10-20)
- Codex keeps the user's provider: the `model_provider` selected in the user's `config.toml` and its `[model_providers.<id>]` table are passed to isolated Codex launches as `-c` overrides, identically for `exec`, `app-server` and the exec fallback; a provider table holding an inline credential refuses the launch instead of copying it
- Quota and failure classification is agent-scoped: a hold uses only signatures of the agent that produced the output, recovery times come only from the agent's own reset phrase or a typed field, holds longer than 24 hours or needing a human require provider-attributed evidence, and Codex app-server typed errors are classified directly; failures no rule recognises are recorded as `unclassified_failure` for review
- A failed PTY run whose agent-scoped excerpt shows a quota refusal continues on the next route with a transient model hold, without promoting a long hold
- The Gemini CLI agent is removed: naming `gemini` as an agent, judge, peer reviewer, cascade entry or team agent fails with a migration hint (`agy`, a Google provider through `opencode`/`kilo`, or a custom agent); stale `[gemini]` settings are ignored and stored history keeps the original agent names. Qwen Code remains a built-in agent with its own quota signatures and reset parsing
- Release builds on platforms without `/proc` no longer warn about an unused `mut` in the process monitor


## v11.4.0 (2026-10-20)
- Read-only concurrent changes: a `--read-only` launch whose recorded provenance proves aid's restrictive native profile (Codex app-server or exec) reports checkout changes made during the run as an input-instability warning with baseline/current HEAD and the changed paths, instead of a read-only violation; unproven launches (Claude, custom agents, missing provenance) still fail
- Claude mid-run input: Claude tasks run with streaming input, so `aid steer` and `aid reply` reach a running Claude task and record acceptance only when Claude replays the message; a steer write that fails is recorded unconfirmed without ending the run
- Hard-cap wrap-up is requested by the worker itself at 90 % of the deadline it enforces (PTY, Codex app-server and piped runs), with the reaper as backup and one request per task; read-only tasks get a report-only request
- Usage survives a killed task: usage-bearing completions are checkpointed as they arrive, and worker timeout, reaper and stop settle tokens and cost from the latest checkpoint; Claude's cumulative `total_cost_usd` is never summed and `modelUsage` is preferred for tokens
- Remote verify infrastructure outcome: an rbox-routed verify that failed before its command ran (offline box, ensure-stamp refusal, sync, lock) records the infrastructure outcome instead of a failed verify; an auto-picked box is re-picked once within the deadline; `aid show` keeps the diagnostic line
- Diagnostics are kept: the reaper appends to the agent's stderr instead of replacing it, worker stderr goes to a per-task worker log, and a preparation error after the pending row settles with its own text


## v11.3.0 (2026-10-16)
- Claude API account routes: `[[api_route]]` entries run Claude Code against one Anthropic API account whose key stays in the macOS keychain (inline apiKeyHelper, provider env scrubbed, disk setting sources disabled, launch refused when Claude Code managed settings exist)
- Route spend is the month-to-date cost of completed route tasks in the UTC month, checked at launch against `monthly_budget_usd` with `over_budget = "stop"` or `"bill"`; credit-balance refusals hold the route until the next UTC month
- A route task that never reports `apiKeySource = "apiKeyHelper"` holds its route before the next launch, however the task ended; an observed mismatch kills the task and holds the route; clear with `aid config clear-limit <id>`
- `aid agent quota --json` prints agent rows and API-route rows (month, spend, budget, unpriced tasks, billing state, pace penalty, reset time, hold) with stable field names
- Stream result lines whose text starts with `[MILESTONE]` now keep their cost and token usage; a milestone line is recorded once unless it also completes the task


## v11.2.0 (2026-10-16)
- Codex mid-run steering: Codex tasks run on `codex app-server`, so `aid steer` reaches the running turn and records a receipt only after Codex accepts it; startup or precondition failures fall back to `codex exec`
- App-server uses one stable `$AID_HOME/codex-home` mirror of the real Codex home (symlinks only, user `config.toml` excluded), so `aid retry` resumes the same Codex thread
- Plan-aware routing: subscription overage billing is distinguished from in-plan usage when choosing routes
- Modules moved into layer directories (#152); README rewritten; Factory CLI settings no longer tracked
- Test executables are created without holding a write descriptor (no ETXTBSY); the cargo shim is sourced from its runtime path; PTY queued-reply test waits for child exit


## v11.1.0 (2026-10-14)
- Input truthfulness: `aid steer`, `reply`, `respond`, `unstick`, auto-nudge, group broadcast and wrap-up now report what aid actually did (queued, file published, or written to the PTY with consumption unconfirmed) instead of claiming the agent received or acknowledged the message
- Codex tasks refuse interactive input: `codex exec` never reads its terminal, so steering a Codex task fails with a pointer to `aid retry -f`
- Events recorded by aid 11.0 and earlier may still read "Acked reply" or "Steered"; those recorded a PTY write or a queued file, not a confirmed receipt. aid does not rewrite stored history
- `--verify` commands run through the shell (`sh -c`) on every route; plain `cargo check|test|clippy` still uses the build runner, and the command's exit status decides the outcome
- Test hygiene: faster pipe-drain fixture and neutral names in fixtures


## v11.0.0 (2026-10-14)
- Failure truthfulness: a failed, stopped or interrupted task now reports what actually happened
- `aid stop` settles the task (stopped status, completion time, duration and completion event) before signalling the worker; a racing worker, reaper or wait can no longer rewrite it as "worker died"
- Automatic follow-ups (verify/judge retry, iteration, `--retry`, cascade, batch fallback, quota continuation) are never inserted or launched under a stopped parent; explicit `aid retry` and `aid batch retry` still are
- Failed and stopped rows always carry `completed_at` and `duration_ms`
- Idle watchdog: after first output, a descendant whose CPU time grows, or an `ssh`/`rbox` wait in the agent's process group, counts as activity, so a task waiting on a silent remote build is no longer killed as idle; the detached worker enforces the `--timeout` cap itself
- Codex "Selected model is at capacity" and exhausted 503 reconnects are classified as transient provider capacity with a two-minute model hold, separate from quota and plan walls
- Refusal signatures: a failed OpenCode run with a decoded 401 stream error sets an auth hold; weekly and monthly Droid Core refusals set a dated hold; Claude `seven_day` rejections hold until `resetsAt`
- For `--timeout` of 600 s or more, aid asks the agent once at 90 % to commit and write its report (not for read-only tasks or agents without steer support); a `--timeout` below 300 s warns that the unit is seconds
- The caller's brief and retry feedback are never compressed: only auxiliary context is bounded, with in-place omission notes and one `Prompt context bounded:` warning; a template without `{{prompt}}` gets the brief appended
- Native Codex `--read-only` runs launch under a read-only permissions profile with one fresh staging directory as the only writable path; aid publishes the staged report and output after settlement and records a missing delivery instead of showing an older report
- Batch auto-fallback is authorised per task: one task's `fallback` no longer lets its siblings switch agents
- Remote build auto-selection uses `rbox pick --tool rust --repo <main-working-tree>`
- The release script updates the README version badge


## v10.52.1 (2026-10-09)
- Price and score feeds refresh in a detached download that survives short commands; a download is validated before it replaces the cache, so a failed or partial fetch never overwrites good data
- `aid advise` starts the feed refresh too (it previously never fetched the score feed); it still creates nothing in a fresh aid home


## v10.52.0 (2026-10-09)
- Score models from third-party leaderboards (Terminal-Bench 4.0, Epoch, LMArena) served by the price relay at `/v1/scores.json`; aid no longer assigns capability scores of its own
- Remove the per-CLI capability matrix, the hand-written catalog `capability` field and the complexity bonus; `aid agent list --json` drops the per-agent capability map and carries leaderboard evidence per model
- Routes without leaderboard evidence score a neutral base and are never excluded by the capability floor; only an evidenced shortfall is `below_floor`
- A Terminal-Bench result applies only to the exact CLI and effort it measured; other CLIs use the model-level source and are marked harness unmeasured


## v10.51.0 (2026-10-08)
- Recognize Claude Code subscription quota refusals (rejected `rate_limit_event`, error results) and hold the claude route until the stated reset; unrelated `|<unix>` suffixes and plain prose no longer create holds
- Remove inherited per-CLI config redirect variables (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `GEMINI_CLI_HOME`, ...) from task launches, including PTY launches
- Resolve batch `env_forward` values at launch so they never enter saved specs; write background job specs owner-only
- Sum OpenCode-format step usage (OpenCode, Kilo, MiMo Code, custom parser delegates) instead of keeping the last step
- Price Codex and Claude completions by token component (uncached input, cached input, output, cache writes at 1.25x input) when recording task cost
- Record the dominant model from Claude `modelUsage` and Gemini stats instead of the alphabetically first entry
- Scope quota headroom penalties to windows that cover the requested model; ignore expired and soon-resetting short windows
- `scripts/remote-test.sh` exits 66 when a test filter matches no tests


## v10.50.0 (2026-09-30)
- BREAKING: duplicate CLI paths are removed; each operation has one command. `aid kill <id>` is now `aid stop <id> --force`; `aid output <id>` is `aid show <id> --output --full`; top-level `aid summary`, `aid finding` and `aid broadcast` are `aid group summary <wg>`, `aid group finding add|list|get|update <wg> ...` and `aid group broadcast <wg> <message>`. The removed verbs fail as unrecognized subcommands.
- BREAKING: `aid config add-agent` (a stub that printed "not yet implemented") is removed; register a custom agent with `aid agent add <name>`.
- BREAKING: `aid watch --wait` is removed; use `aid wait <id>` (or `aid wait --group <wg>`) for blocking completion checks. Global `-q`/`--quiet` no longer turns `aid watch` into a blocking wait; it only reduces informational output.
- `--read-only` is enforced after the agent exits: aid compares the Git run directory (the working directory when `--dir` is omitted) with a snapshot taken at dispatch — content changes to already-dirty files, new untracked files, deletions, mode and symlink changes, gitlink commits, and nested repository HEADs. Any change outside the task's result file, its `-o/--output` file and aid-owned paths marks the task Failed with an error listing the paths; files stay in place and aid does not commit, stash, revert or retry. A non-Git run directory proceeds with a warning event; a Git error fails the task. Not compared: ignored files, paths outside the run directory (from a repository subdirectory only that subtree), the run repository's own HEAD, branches and tags, and uncommitted files inside nested repositories. Claude read-only runs keep Bash, Read, Glob and Grep and deny editing tools. Adapter warnings now say the agent itself is not sandboxed.
- `--read-only` runs no longer inherit the project's default skills from `.aid/project.toml`; an explicit `--skill` still applies. The dispatch log names `.aid/project.toml` as the source of project default skills.
- Droid and Oz tasks report cost as `unknown` instead of `$0.00`: a 0/0 catalog row counts as a price only on a `free` tier row. A `max_task_cost` ceiling on such a route now prints and records a dispatch warning that it cannot be enforced, instead of silently never firing.
- An explicit `pricing.json` override now wins over every other price source, including static catalog rows and subscription inclusion. Resolution order is override, subscription, catalog row with a real figure, exact price-feed id, then unknown. The price feed prices only the vendor's own CLI (codex, claude, gemini, grok); reseller routes without a catalog figure or override cost `unknown`. `aid config pricing`, `aid agent list --json` and the agent summary display the same resolved price that cost estimation and cost ceilings use, printing `unknown` (JSON `null`) when none resolves.
- Codex served-model caches track the modification time and size of `$CODEX_HOME/models_cache.json`; when Codex refreshes that file, aid refreshes its disk and in-process model lists on the next lookup (including in a long-running `aid mcp`), so newly served models such as `gpt-6.1-sol` are accepted without waiting for the 24-hour cache to expire.
- agy `--help`/`--version`, codex `--version` and capability checks, and dispatch-preflight CLI checks run under the same 10 s deadline as served-model probes (500 ms for binary identity checks), with output capped at 64 KiB; a probe that times out is killed rather than left running, so a hung agent CLI no longer blocks dispatch.
- A nested `aid run` started inside a dispatched task no longer links the parent's `.aid-build-shims` and `.aid-tmp` into its isolated home; remote-build previously refused the child's shim directory.
- `aid reply` and `aid respond` refusals for one-shot agents name the route for new direction: `aid stop <id>` then `aid retry <id> -f "..."`.
- `aid advise` quota penalties and candidate quota use the resolved model's metered group; a hold on another group of the same agent no longer penalizes the route.
- `aid run` hints use the same ranker as `aid advise`, with declared-profile defaults (`moderate`/`standard`/`normal`/`standard`) and the inferred kind; prompt keywords never select a budget route. Hints stay silent for prompts under 20 characters, with `--no-hint`, or when the recommendation matches the chosen agent.
- `aid advise` recommends only an installed, enabled route outside weaker-caller-pool exclusions; `recommended` is `null` when none remains. Claude stays listed but is recommended only with a team preference; `aid run claude` is unaffected.
- A background worker builds its configuration from the task's saved dispatch arguments; a task with no saved dispatch arguments fails, runs its `on_done` hook as failed, and notifies once. A task dispatched without a working directory keeps none in the worker, so verification and settlement are skipped as before.
- Dispatching agy with a requested model fails at preflight when the installed agy's `--help` does not define `--model`, instead of silently launching agy's default model; a help probe that fails or times out skips the check with a warning.
- `aid advise` excludes Gemini's individual tier (`superseded_by_agy`) when agy is installed.
- Retries (`aid retry`, `aid batch retry`, verification and checklist retries, iterate, hung-task and model self-heal retries) rebuild their arguments from the task's saved dispatch arguments plus named per-retry overrides; `aid batch retry` resumes the latest recorded session on a same-agent retry when the agent supports resume.
- The task store runs a one-time migration (`PRAGMA user_version` 0 to 1) that marks tasks with a recorded backup attempt, so the atomic claim alone guarantees a single backup attempt per task. The migration scans only indexed milestone and error events that can carry a backup marker.


## v10.49.0 (2026-09-25)
- `aid classify --batch <items.jsonl> --out <results.jsonl>` runs one set of TypeSafe Jev questions over many items: `--jobs N` (default 4, cap 16) with a shared 429/529 backoff, one JSONL result line per item as it completes, `--resume` to skip ids already answered, a stderr summary with per-option counts, and exit 6 when any item failed. Every item is screened for secret-like content and size exactly as in single mode.
- `aid accept` works for a task whose shared worktree a sibling task already collected: it proves the recorded final commit is durable (object present and reachable from a ref) and refuses otherwise, so `aid gc --task` can then finish the cleanup.


## v10.48.2 (2026-09-25)
- `aid setup` gains a TypeSafe (Jev) step: it reports whether the login keychain holds `typesafe-api-key` without reading it, and on `y` runs `security add-generic-password -U -w` with the terminal attached so the key is typed at a hidden prompt and never passes through aid's argv, environment, files or logs. Without a TTY it prints the command to run instead. After storing, one small classify call reports `OK` or `FAILED: <reason>`.


## v10.48.1 (2026-09-25)
- Cursor dispatch no longer launches grok's `agent` binary: grok 1.0.40 installs `~/.grok/bin/agent`, whose help mentions `cursor-worker`, and the Cursor identity probe accepted any help text containing "cursor". Every `aid run cursor` then ran grok with Cursor's arguments and failed in 0s on `--force`. The probe now requires "cursor agent", and dispatch and availability share that one marker.


## v10.48.0 (2026-09-25)
- Add `aid classify` and the MCP `classify` tool: ask typed questions (noul, choice, score) about a text or JSON state through TypeSafe Jev (`jev-1.13.0`) and get validated JSON back; the key is read from the macOS keychain, passed to curl only on stdin, and secret-like or oversized state is refused
- A declared writable `--kind` (simple-edit, complex-impl, frontend, testing, refactoring) is no longer switched into audit report mode by prompt wording, including on worker re-dispatch and retry; `aid show` flags a missing result only when a result file was requested
- `aid advise` and `aid run` resolve the model through one function; advise reports the model that will actually run, whether it is pinned, and its source (explicit, sticky, budget route, CLI config, or agent default)
- Served-but-uncatalogued models are listed as unrated, and an agent CLI's configured default (e.g. codex `config.toml`) is reported as the default model
- Route evidence is reported only when observed: quota without a probe reads `unknown`, a not-signed-in failure is recorded as `auth: failed` for one hour, not-installed agents are ineligible, and `claude` appears in `aid agent list`
- Advise excludes weaker models on the caller's own provider pool when the caller model is known (`--caller-model` / `AID_CALLER_MODEL`) and demotes them otherwise
- Prices come only from exact matches or explicit overrides; unknown prices are stored as unknown, and a `max_task_cost` that cannot be enforced for an unpriced route is reported at dispatch
- Cursor availability uses one binary predicate across advise, agent list and preflight; the client shows an unknown quota as neutral


## v10.47.1 (2026-09-23)
- Fix premature success from aid wait and aid watch --wait by waiting for worker delivery and verification settlement, including group and implicit task selection.
- Publish background job specs atomically and retain the settlement barrier through worker error handling; interrupted settlement reports an error instead of provisional success.
- Preserve shared-checkout artifacts in private-index recovery refs without changing the principal branch or index.
- Enforce and report budgets using the resolved target project identity across --dir, linked worktrees, batch and retry.
- Restore strict clippy checks and add default/Web build, test and lint coverage to CI.


## v10.47.0 (2026-09-15)
- Degraded quota is now named on every dispatch-time surface: the session-start hook line prints `DEGRADED (98%, resets 08:10)` instead of `ok`, `aid agent list --json` carries `degraded`, `probe`, `used_percent`, `resets_at`, `window` and `stale` from the live availability check, and `aid run` prints a one-line warning before launching on a Degraded route. No diversion: the caller keeps the route it named. Before this, three surfaces flattened a 96%-used codex window into `ok` and eighteen dispatches landed on it unseen.
- Remote build re-pick on disk admission refusal: `rbox pick` now receives the main working tree so warm-target affinity matches the repository, and when the pinned box refuses verify with exit 69 (below the `scheduling.min_free_gib` floor) aid records a milestone, re-picks once excluding that box, persists the new box on the task and re-runs verify. A failed re-pick or a second refusal is an `InfrastructureFailure`, never an agent failure. `scripts/remote-test.sh` and `cargo.sh` map 69 through unchanged.
- AWAIT false positives on buffered agents are gone (wi-e49c): agy and grok print one line to the PTY and then work in their log, and the idle prompt detector marked that line as a prompt after 2 s, so tasks showed AWAIT for their whole run. The idle prompt now requires the agent's logs to have been silent for the task's idle-warn window (180 s by default; a real agy log measured gaps up to 145 s while working), and a task already in AWAIT returns to RUNNING when its logs grow. Immediate prompt shapes (`Continue? `, `(y/n)`) and streaming agents are unchanged.
- `aid run --dir <other repo>` no longer injects the caller's cwd project (wi-106c): rules, knowledge, project state and default skills are resolved once per dispatch from the `--dir` checkout — the same resolution verify, team and timeouts already used — and from no project at all when `--dir` is outside a git repository.
- A logged-out oz is held instead of dispatched (wi-69c7): `Your credentials are invalid` is a NeedsHuman signature, and every NeedsHuman hold now reads `needs human: <reason> — fix, then aid config clear-limit <agent>` on `aid agent list`, the session-start hook line and `aid doctor` instead of a bare `LIMITED`. `--urgency background` still keeps a clock or windowed hold selected but no longer executes an agent whose hold only a person can lift.
- `aid gc --task` succeeds after a sibling task already removed the shared worktree (wi-4df0): a worktree absent on disk and unregistered is treated as already collected — the commit, its ref and the manifest are still proven against the repository's common git dir and durability is recorded; only the clean-tree and live-HEAD checks are skipped. gc never runs a repository-wide `git worktree prune`, and a failing `git worktree list` is an error, not absence.
- `scripts/release.sh --dry-run` fails on orphan hygiene exactly like the real release (wi-5eef): it prints `dry-run: would fail: release hygiene check (N orphan branches, M orphan worktrees)` and exits non-zero, maps each orphan worktree to its task ids with the `aid accept` / `aid gc --task` commands, compares paths canonically, and treats a worktree whose `.aid-lock` names a live pid as held by a running task rather than an orphan.


## v10.46.1 (2026-09-14)
- Project config reaches every checkout: when a linked worktree (including a `git worktree add --detach` checkout) has no `.aid/project.toml` of its own — typically because the repo excludes `.aid/` from git — aid now loads the main working tree's `.aid/project.toml`. A local copy still wins. This closes the hole where `aid run --dir <detached checkout>`, the container project id and `[backup]` all ran with no project defaults. The main-working-tree resolver is shared between config discovery and project identity (`src/project/worktree.rs`); `resolve_project_id` stays main-first.


## v10.46.0 (2026-09-13)
- Artifact backup to Google Drive through the `gws` CLI (#118): `aid run --backup TARGET[:FOLDER]` or a project `[backup]` table (`target`, `folder` with `{project}`/`{date}`/`{task_id}`/`{branch}`, `include` = export/diff/transcript, `on` = complete/fail; global default folder and binary under `[backup.gdrive]`) bundles a task that ran and settled done or failed into `<task_id>-<sha>.tar.gz` and uploads it once at the end of the post-run lifecycle. `--no-backup` opts out and `aid retry` inherits the setting. `aid show` prints `Backup: <url>` and `--json` carries `backup_url`. Upload failures are recorded as milestone events and never change the task's status, exit code or reported error. Tasks ended by `aid stop`, by the background reaper or before the agent started are not backed up.
- A project-level `remote_build = "auto"` falls back to a local build with one warning when `rbox` is not on `PATH`; an explicit `--remote-build` or a project default naming a box still fails without `rbox`.
- Replacing a waiting task row at dispatch goes through the status-transition guard and aborts when the row is no longer waiting; a rejected status transition is recorded as an error event on the task instead of only a stderr line; the `AID_STATUS_GUARD=warn` escape hatch is removed.
- opencode tool-call events keep their full arguments under `metadata.full` (shown by `aid show --output --full`) instead of cutting them at 60 characters.
- `src/cmd/run_*`, `src/cmd/show*` and `src/cmd/batch*` moved into the `src/cmd/run/`, `src/cmd/show/` and `src/cmd/batch/` submodules; module paths and behaviour are unchanged.


## v10.45.0 (2026-09-12)
- `aid run --remote-build [<box>]` routes the agent's `cargo build/check/test/clippy/bench/doc` to an rbox build box through a `cargo` PATH shim; the agent, its PTY, steer/respond and idle detection stay local. Bare flag or `auto` picks a box with `rbox pick --tool rust` once at task start; the box is stored on the task, reused by `aid retry`, and exported as `AID_BUILD_BOX`.
- The verify command of a remote-build task runs with the same shim and box, so a plain `cargo test` verify also runs remotely.
- Project key `remote_build = "auto" | "<box>"` in `.aid/project.toml` and batch TOML; CLI wins. `--remote-build` rejects `--sandbox` and `--container`.
- The shim preserves the caller's workspace-member directory remotely (creating it if sync omitted it), passes global cargo options, explains rbox exit codes 75 and 124, and prints a heartbeat during silent phases.
- `aid show --json` omits `remote_build` for tasks that never set it.
- Failed tasks keep their agent stderr in the task log: the watcher flushes the stderr replay before completing and persists captured stderr incrementally, so a loaded host no longer loses the last error lines (fixes the intermittent `streaming_watch_fast_fail_preserves_stderr_in_log` failure).


## v10.44.0 (2026-09-11)
- Fix `cmd::clean::tests::failed_task_home_removal_does_not_abort_later_homes` depending on the ambient HOME and filesystem permissions: the test now injects home resolution and the removal failure, so aid-on-aid task verifies and root runs no longer report a false failure.
- Record Cursor's monthly `ActionRequiredError: You've hit your usage limit` refusal as a hold on the dispatched model group until the end of the stated cycle date (30-day hold when the date is missing); previously the task failed and cursor stayed dispatchable.
- Derive the dispatch model-info line from a new `Agent::default_model()` instead of a hard-coded table; self-heal retries are labelled as such and custom/delegate agents with an unknown default no longer print "CLI default".
- `scripts/remote-test.sh` and the project verify (`.aid/project.toml`) run the suite on the build box through `rbox exec` as a non-root build user with a real git checkout; the six root/no-`.git` test skips are gone.
- Create and probe every directory aid grants to a sandboxed agent (cargo target `_base`/branch leaf, a task-private TMPDIR) before launch, and pass codex writable roots for regular checkouts too; a granted-but-absent directory used to be unwritable and silently forced a cold temp build.


## v10.43.0 (2026-09-11)
- Fix `aid run` / `aid batch` silently pinning a stale catalog model for a declared `standard` or `premium` budget (codex standard → gpt-5.6-luna, premium → gpt-5.6-sol) so the CLI's own default (e.g. codex `gpt-6-astra`) was unreachable without `-m` or an agent_config default. Standard/premium now leave the model unset; free/cheap still use the catalog; `-m` > agent_config precedence is unchanged. `healthy_model_for` treats an unset model as the agent's default quota group and no longer emits a spurious "model group exhausted" switch when that group is healthy; the held-route fallback pin is preserved. Every explicit-agent dispatch prints the effective model and its source. Simple-task smart routing applies only when no budget is declared.
- Fix `build.rs` embedding the entire `CHANGELOG.md` into one rustc environment variable when git tags were unavailable (source archives, crates.io tarballs): the 218 KB value exceeded Linux's 128 KiB per-string limit and every build of the crate failed with `Argument list too long`. The embedded changelog is now always the newest ten `CHANGELOG.md` releases, written to `OUT_DIR` and included with `include_str!`, so in-repo builds and source archives embed the same bounded text; `aid changelog --git` still reads live tags.
- Release tooling: `scripts/release.sh` honours `AID_RELEASE_TEST_CMD`, and the new `scripts/remote-test.sh` ships the tracked tree over Tailscale SSH and runs `cargo test --workspace` on a build box, so the release suite no longer has to compile on the releasing machine.


## v10.42.0 (2026-09-06)
- Fix `aid retry` and failure salvage never committing partial work in a repo whose `.aid/` directory is gitignored: the rescue `git add -A` named `.aid/state.toml` and `.aid/batches/**` as exclude pathspecs, which makes git exit 1 after staging, and both callers aborted on that exit (regressed in v10.15.0). All aid-driven staging now goes through one helper (`src/worktree/staging.rs`) that asks `git check-ignore` first and passes an exclude only for paths git would otherwise add; merge auto-commit and experiment commits use it too and no longer discard the add's exit code.


## v10.41.0 (2026-09-05)
- Keep the interactive task dashboard responsive during large history refreshes.
- Replace repeated latest-event scans with indexed per-task lookups and render only visible task rows.
- Add redacted command rejection history with aid errors and actionable, aggregated dispatch validation.
- Document command constraint findings and add real-terminal and CLI regression coverage.


## v10.40.0 (2026-09-03)
- Fix a foreground `aid run` / `aid retry` losing its agent when the caller's timeout kills it. v10.37.0 stopped aid from signalling the agent, but aid held the agent's stdout pipe, so its hard exit killed the agent with SIGPIPE on the next write — proven by a control where the identical child survives with stdout on a file and dies on a pipe. Foreground now dispatches the same detached worker `--bg` uses and attaches a watcher; the worker is double-forked out of the caller's process tree, since a tree-walking killer follows PPID and neither a new process group nor a new session escapes it.
- Fork the worker before the tokio runtime exists. Forking a process that already has runtime threads left the child waiting forever in `BlockingPool::shutdown`, so every finished task leaked a stuck `aid __run-task` process.
- Load job specs written by older builds. A removed spec field must not make an in-flight upgrade fail: a single unreadable spec previously aborted `aid board`, `aid stop`, `aid unstick` and every reaper pass.
- Delete the foreground detach machinery it replaces: `handle_foreground_detach`, `should_detach`, `adopt_detached_task` and the `detached` spec marker.
- Carry `budget`, `session_id`, `max_task_cost`, `audit_explicit` and `no_audit` into background specs, so foreground and background runs no longer diverge; `--timeout` keeps its exact seconds instead of truncating to whole minutes.
- Add `tests/foreground_worker_survival_e2e.rs`: real signal-level acceptance for tree-kill survival, SIGINT stop, and the foreground exit-code and stdout contract, with teardown that leaves no orphaned processes.


## v10.39.0 (2026-09-03)
- Fix the isolated-`$HOME` symlink leak that made an agent CLI undispatchable host-wide. The isolated home is a symlink farm over the operator's real home, so an agent that self-installs writes its payload into the real `~/.local` but records the task-home path as the link target; removing the task home then leaves a dangling entry in the operator's `PATH` forever. Observed twice for real, four weeks apart, both cursor. Every path that removes a task home — `IsolatedHomeGuard::drop`, the stale-home pre-clear, and `aid clean` — now rewrites those links back to the real home first, matching by path component rather than string prefix.
- Only rewrite a link when the rewritten target exists and is not the link itself; anything else is left byte-identical, warned about, and excluded from the repaired count. An unrecognised path shape is refused rather than guessed at, and `..` / `.` components and empty remainders are rejected outright.
- Never remove an isolated home after a sweep that did not complete. A failed sweep followed by the delete is how the original dangling link comes back, so the home is now preserved and `aid clean` retries it later.
- `aid doctor` reports symlinks in `~/.local/bin`, `~/bin` and `~/.cargo/bin` that point into any `~/.aid/tasks/*/home` or `~/.aid/tmp_home/*` path, with the rewrite that would repair each; `aid doctor --apply` performs it. This is the only thing that can repair damage left by a task home that is already gone.
- Resolve Cursor's `agent` binary by walking `$PATH` and identity-probing each candidate instead of trusting the first hit. Cursor's installer no longer creates `cursor-agent`, and xAI's Grok CLI installs a binary called exactly `agent`; when it came first in `PATH`, aid reported cursor uninstalled and refused every dispatch while a working install sat on disk.


## v10.38.0 (2026-09-02)
- qwen dispatches can write files again. qwen-code 0.22.3 defaults a non-interactive `-p` run to `permission_mode: auto`, which ships no `write_file`, no `edit` and no shell tool, and aid never passed an approval-mode flag — so the model read the repo, wrote a correct plan, explained it could not write, and exited 0. Every one of the 27 qwen tasks dispatched between 2026-08-07 and 2026-09-02 changed zero files and every one was recorded `done`. Normal dispatches now pass `-y`; `--read-only`, which the adapter used to refuse outright, maps to qwen's native `--approval-mode plan`, and the result-file exception is preserved as it is for gemini and agy. `-y` is absent from `qwen --help` and still accepted by its parser — verified against the live CLI, not read from the docs.
- A qwen run whose token plan is exhausted is recorded as failed instead of done. The quota channel opens one slot for qwen's terminal envelope and read it as `envelope["text"]`; qwen emits that text under `result`, so the slot had never returned anything and no `rate-limit-qwen` marker had ever been written. Ten exhausted runs were stored `done` with exit 0. The tests that covered the slot asserted against a `{"type":"result","text":…}` shape qwen does not emit; they now run off a real captured envelope, and a third test that bypassed the channel splitter entirely was rerouted through it.
- `aid show --output` no longer reports "unrecognized JSON log format" for an agent aid already identified, and no longer prints a claude report twice. The output extractor now reads a terminal envelope's top-level `result`, and the recorded agent name is passed down instead of `None` — aid had been sniffing for an agent whose kind was on the task row. The terminal text is emitted only when no assistant content was collected: claude and qwen carry the same text in both places, so an unconditional read doubled the saved `output.md` for every claude task, and commandcode's `finalText` had to keep flowing unconditionally.
- A task whose worker died no longer reads RUN for a day. The orphan reaper skipped any task with no background spec, and the spec is cleared by a Drop guard when the worker exits — so a worker that died after clearing it left the row unreachable until the 24-hour hard cap. Measured on this machine: four running rows, one silent for 14 hours. Spec-less tasks are now judged by the same liveness signals as the rest, and yield to the hard-cap path past 24 hours so that "idle past its window" and "exceeded maximum runtime" stay two different recorded facts. A live foreground run is unaffected: its spec exists, so its own `--idle-timeout` still governs.
- An agy child that reports a terminal executor failure in its private diagnostic log and exits 0 is recorded as failed. With partial stdout and a zero exit code the watcher had recorded such a task Done with verify passed, so a run that never did the work was indistinguishable from one that did. Agents now declare whether their diagnostic log proves terminal failure; agy recognises only the exact `agent executor error:` marker, and an ordinary recovered tool error stays a success. The three fixtures are real captured children.
- An explicit `--dir` into another repository now uses that project's own configuration. Cross-repository dispatch inherited the caller's verify command, agent cache, worktree seed and managed Cargo target namespace, so work sent into another repo was verified with the wrong command and built into the wrong cache. `target_dir_for_worktree` is replaced by `target_dir_for_project` at every call site, and there is no caller-config fallback when the explicit target has no config of its own.
- AID Command ships: a macOS and iPadOS console over a new authenticated client HTTP API, with live fleet state over SSE, Keychain-backed auth, and Hangar / Cargo / Mission Brief screens. The live acceptance probe now owns exactly one server process, waits for authenticated readiness and reaps that pid rather than matching broadly, so a probe phase can no longer report against a server it did not start.


## v10.37.0 (2026-08-19)
- A foreground `aid run` or `aid retry` killed by the caller's timeout no longer takes the agent with it. The spec records a deliberate detach, aid exits without signalling the agent, and the reaper adopts the task instead of reaping it. Before this, the agent died and the task recorded STOP — and the reattach hint aid printed, `aid watch --wait <id>`, was itself the next `aid` process whose zombie sweep did the killing.
- An adopted task whose agent exited unobserved no longer reads as success. A kill, a crash and a clean finish are indistinguishable once the worker that would have captured the exit code is gone, so unless a Completion event survived the detach the task records `Unverified(NoResult)` with verify status `unobserved`: `aid board` shows `DONE [VNORESULT]` and does not count it done, `aid watch` exits non-zero, and the JSON surfaces carry `"outcome":"unverified"`.
- An orphan agent with no detach marker is still killed and its task still recorded as failed. The existing regression test passed a pid that was never alive, so nothing pinned the live case; widening the adoption gate now turns the new test red.
- droid's weekly Core 402 holds only the Core pool instead of parking Standard with it. Captured live: `You've reached your weekly Droid Core usage limit (resets in 2 days)`. The standard refusal names Droid Core inside its own body, so the needles are ordered to keep a standard refusal out of the Core pool, and a droid refusal that names neither tier still holds the whole agent.


## v10.36.0 (2026-08-19)
- droid is no longer written off for a week by a single refusal. Factory meters a `standard` pool and a `core` pool separately, so a weekly or 5-hour standard 402 now holds only the standard tier: `aid agent list` reports droid `PARTIAL`, and dispatch stays on droid and switches to a Core model instead of leaving for another agent. Measured before the fix: droid took zero dispatches for three days under an agent-wide hold while its Core pool sat at 1% used and served free.
- Core membership comes from Factory's own `billingPool` table and its `?? "standard"` default, not from probing. A model Factory adds upstream is therefore classified as standard until Factory says otherwise, and an unknown, aliased, whitespace-padded, or router (`auto`) name never lands in the live tier.
- droid's model catalog grew from 4 rows — three of them CLI aliases — to the 44 models droid 0.199.0 actually serves. No per-token prices are invented: Factory publishes none and `estimate_cost` already returns `None` for droid, so the rows carry "no figure" the way the grok rows do. `--budget` now selects a Core model, the one tier that survives a spent standard pool.
- A droid refusal that names no tier — `402 payment required: reload your tokens`, which a purchase ends rather than a clock — holds the whole agent again even when a model was on the dispatched route. Keying holds by metered unit had made the dispatched model always win, which would have kept sending Core work at an account that can serve nothing.
- `aid agent list` and `aid advise` now read droid's real quota from aidbar's `droid` probe, which reports Factory's standard and core windows with a published window end, instead of printing `no probe` and recovering the hold on a cooldown guessed from the refusal text. Headroom on the core pool still does not release a standard hold.


## v10.35.0 (2026-08-18)
- `aid agent list`, `aid advise`, and cost reporting now see the models the opencode CLI actually serves: the catalog grew from five `opencode/*` rows to 187, including the `opencode-go/*` provider that every dispatch on a Google-One-style setup depends on. A discovered model aid cannot price reads as unknown rather than free, a static catalog row's own price outranks discovery, and a self-declared free name is recognised by suffix (`-free`, `/free`, `:free`) for every provider instead of an arbitrary family allowlist.
- A held-route substitution no longer loses its model to a served-list miss. The pin aid chooses when it re-routes away from an exhausted model family is kept when validation cannot confirm it, because a missing served-list entry is cache lag rather than proof the model is unservable — and dropping it sent the task back to the agent's own default, which is the family the substitution had just escaped.
- A quota hold no longer promises a recovery aid cannot observe. A refusal classified as windowed is released only by a dated usage snapshot with headroom, so on a route with no live quota probe that condition can never be met; such a hold now states plainly that it needs `aid config clear-limit`, and `aid agent quota` says so too.


## v10.34.0 (2026-08-18)
- `aid run` and `aid batch` now honour the per-agent default model in `~/.aid/agent_config.toml`. It was unreachable: dispatch pre-filled a catalog model by declared budget before the config was ever read, so a configured `opencode-go/glm-5.2` still dispatched `opencode/glm-5.2` — a provider group that had been quota-held since Aug 13, which sent every plain `aid run opencode` to a substitute agent.
- One shared resolver now decides the model for both run and batch: `--model` > configured default > catalog by declared budget. A configured default that outranks a declared free or cheap budget now says so instead of claiming the agent has no eligible model.
- A held-route substitution no longer hands work to an agent whose model family is already exhausted. The fallback is pinned to a group that can still serve — agy's claude family rather than its spent gemini one — and a candidate whose every family is held is skipped instead of dispatched into a dead allowance.


## v10.33.0 (2026-08-17)
- `aid agent list`, `aid advise`, and cost reporting now see the models an agent CLI actually serves: agy's catalog grew from 3 entries to all 14 that `agy models` returns, including the whole `gemini-3.7-flash` family, which aid previously could not name at all.
- A discovered model's price and capability stay explicitly unknown instead of defaulting to zero: `aid agent list --json` renders them as `null`, `aid run --model <discovered>` reports `Estimated cost: unknown`, and `aid advise` neither charges $0.00 nor scores the model as the worst available.
- Discovery reads only the served-model disk cache, never a network probe, so a cold or stale cache cannot delay a dispatch; a failed or empty probe still allows the run rather than rejecting the model.
- Pricing resolution moved into `model_catalog_resolved` and `cost::pricing_resolution`, leaving prices and `aid advise` rankings unchanged for every model already in the catalog.


## v10.32.0 (2026-08-17)
- Dispatch, advise, scoring, and `aid agent quota` now share one hold predicate, so a recovered route is no longer refused after aidbar already shows headroom.
- Grok Build 402 and Cursor premium `you're out of usage` are dated-window holds: a newer aidbar snapshot with `resets_at` and unused capacity releases them. A percentage without a date cannot.
- OpenCode prepaid, Copilot monthly, and Gemini `IneligibleTier` stay person-only. A bare 429 is no longer a hold and no longer scores −10.
- `aid advise` ranks remaining headroom without boosting unused quota, and each candidate JSON object now carries a `quota` field.
- `aid agent quota` prints live used percent and probe age. Background wait no longer loops on a prepaid hold. Dispatch never probes the provider.
- Adapters mark quota only from provider refusal channels, so model-authored text cannot forge a hold.


## v10.31.0 (2026-08-14)
- Model validation now actually fires for slow CLIs. The served-model probe capped at 2 seconds while `agy models` takes 3.9s and `grok models` 2.3-2.6s, so the probe always timed out, returned nothing, and aid accepted any model name at all — a nonexistent model dispatched without a word. The probe now allows 10 seconds and caches its result on disk for 24 hours, so the cost is paid once rather than on every dispatch.
- A model absent from the cached list triggers one refresh before aid rejects it, so a model the CLI gained since the last probe is accepted instead of being wrongly refused for a day.
- Probe output no longer mixes stderr into the model list. Agy's rejection message used to offer `ERROR` and `error` as served models.
- The served-model disk cache is written atomically, so two concurrent aid processes cannot leave a torn file behind.
- Fallback cargo target directories are reclaimed when their task is accepted and garbage-collected, and by `aid clean --worktrees`. A directory is removed only when the working directory it was keyed from no longer exists, so a build running in the main repository is never touched. When nothing is reclaimed, aid now says how many targets it held back and why.


## v10.30.0 (2026-08-13)
- One provider running out of credit no longer takes its whole CLI offline: a refusal is attributed to the route aid actually dispatched, so a sibling provider that is still serving stays available.
- A model aid picked for you is no longer mistaken for one you named. Stale catalog entries degrade to the agent's own default with a warning, while a model you asked for by name still fails loudly if the CLI does not serve it — on first dispatch and on retry alike.
- Retrying a task now replays the directory the original run actually used, instead of whichever directory you happened to be standing in. Agents that key their saved sessions by working directory can resume again.
- A fast failure whose only output went to stderr no longer leaves an empty log; the reason is preserved, bounded, and only for agents that exited on their own.
- New: docs/multimodal-capability-matrix.md records, per agent, which modalities are measured, which are unsupported, and which are simply unknown.


## v10.29.0 (2026-08-13)
- A sandbox that refuses writes to the cargo target directory no longer reads as a broken delivery: Rust verification now runs through the same cargo runner as `aid build` and `aid test`, so it retries against a writable temporary target and reports what the tests actually did.
- When a build environment genuinely cannot run, the task is recorded as unverified infrastructure rather than failed, so the board stops showing an agent's passing work as broken. A test that really fails is still a failure.
- Known follow-up: every rescued verification writes into the shared fallback target directory, which has no garbage collection and grows by roughly two gigabytes per branch.


## v10.28.0 (2026-08-13)
- Dispatching to grok works again: aid resolved grok-4.5 from a catalog that had gone stale against the CLI's own model list, and its served-model probe dropped every non-default row, so aid refused the very model it had just picked and no `aid run grok` could start at any budget level.
- aid now knows grok-4.6, and both grok rows stay on the unpriced `unknown` tier, so asking for the cheapest option can no longer strand budget selection on a model aid never chose.
- A model aid picked for you no longer turns a stale catalog into a dead dispatch: it is dropped with a warning and the agent's own default runs instead. A model you asked for by name still fails loudly if the CLI does not serve it.
- Recorded why an `aid retry` of a qwen task dies in two seconds, and why the outer sandbox turns a passing verification into a reported code failure.


## v10.27.0 (2026-08-13)
- Two ways aid could show you the wrong thing about your own work are closed: a report belonging to another task, and a merge restoring another task's tree
- `aid show --output` only renders a file it can prove belongs to the task you asked about. A relative `-o` path used to be resolved against the process working directory, so running the command from a directory that happened to hold a `report.md` displayed that file as the task's report — real work from a different task, with nothing marking it as foreign. Relative paths now resolve only under the task's own recorded directory, worktree, or task directory, and are required to stay inside it. When no owned file exists, that is stated and the task's own log is shown instead. `aid judge`, `--context-from` and summary conclusions share the same rule, so a caller who believes they passed a previous task's report into a prompt no longer receives something else in silence.
- Tasks dispatched before this release recorded no directory, so the migration backfills it from each task's stored dispatch arguments rather than leaving historical reports unreachable. One unreadable row can no longer stop the migration or the rest of the backfill, and it can no longer prevent aid from opening its database at all.
- `aid merge` no longer restores a stash that is not its own. It used to `git stash pop`, which takes the top of the stack — so a stash pushed in between, including one from another task's rescue, was restored onto the branch you were integrating on. The stash is now identified by a token aid generates and applied by commit id, never by stack position, and entries are left in your normal `git stash list` rather than dropped. A failed `git status` is treated as an error rather than as a clean tree, a conflicted merge keeps its own result and leaves your untracked files in place while you resolve it, and every failure after the point where your work leaves the worktree names the handle you can recover it with.


## v10.26.0 (2026-08-13)
- One provider running out of credit no longer writes off an entire CLI, and the test suite stopped flaking the release gate
- An opencode refusal is now attributed to the provider it came from. The provider is derived from the model string's prefix, so every provider the CLI serves is covered rather than a list someone wrote down — `opencode models` currently serves five, and the largest by model count was missing from an earlier hardcoded attempt. A refusal that cannot be attributed still holds the whole agent, and a refusal naming `unknown` counts as unattributed rather than as a provider called unknown. Holds are applied after in-agent recovery, so an agent that meters tiers separately (cursor) still switches premium to auto and keeps the agent instead of cascading away.
- Rate-limit markers keep the provider's full refusal message instead of truncating it to 200 characters, and an ISO reset timestamp in the refusal now populates `recovery_at` so the hold can expire on its own. A refusal that carries no usable reset information leaves `recovery_at` unknown rather than guessing one.
- Four tests that failed under concurrent load and passed in isolation are fixed at cause, not by widening their timeouts. `aid reply` injects its poll sleep so the test no longer races a 25ms wall-clock budget; the streaming watcher flushes its log before returning so a reader sees the final line; the verify test polls until the grandchild process is gone instead of sleeping and hoping; the PTY idle test emits above the monitor's poll interval so the idle check it is named after actually runs, and `idle_hang_elapsed` takes an injectable clock so its 600-second boundary is pinned rather than raced. Each is proven by mutation: break the behaviour, the test fails.


## v10.25.0 (2026-08-12)
- Cancelling a task no longer counts against the agent, and aid's own idle nudge no longer masks a hang
- Operator cancellation is recorded as `Stopped`, not `Failed`. Ctrl-C, SIGTERM and `aid stop` all take this path, and every consumer that derives a success rate, a failure count or a webhook status was updated to match, so `aid stats` no longer charges your interruptions to the agent. Genuine failures — crashes, non-zero exits, timeouts, reaper kills, verify failures — still count as failures. Webhooks now receive a distinct `stopped` status instead of silently receiving nothing.
- aid's own idle nudge can no longer be mistaken for agent progress. Inbound echo suppression is bounded by a 30-second window, two matches and a 64-entry cap instead of being consumed by the first match, so the PTY's echo and the agent's immediate repeat are both absorbed while later identical output still counts as real progress. Previously the second echo reset the activity clock, which could keep `hung_detected` from ever firing on a stalled task.
- `aid retry` gained `--model`, `--idle-timeout` and `--feedback-file`/`-F`. Each inherits the original task's value when unspecified. `--feedback` and `--feedback-file` are mutually exclusive, and passing both is an error rather than a silent precedence rule.


## v10.24.0 (2026-08-12)
- Agent reports now read as what the agent actually wrote, and the TUI keeps your place when new tasks arrive
- `aid show --output` no longer corrupts non-ASCII text: ANSI stripping walked the line byte by byte and destroyed every multi-byte UTF-8 sequence, turning an apostrophe into mojibake on 141 of the last 351 tasks. It now reuses the escape stripper that already handled this correctly
- Agent response envelopes are unwrapped for persisted reports: a grok report reached the operator as a single-line JSON blob with escaped newlines on 69 of about 80 recent tasks, because only the gemini extractor was ever tried. Extraction is now agent-aware and shared, and `aid show` also unwraps artifacts written by older versions
- The TUI keeps the task you are looking at: pane focus, per-pane scroll offsets and tree selection are keyed by task identity instead of list position, so a new task arriving or a task starting to run no longer moves the view out from under you. The list stays free to reorder
- The bottom status bar now carries running and total counts, failed count, aggregate agent CPU and memory, and the active filter scope, from state the refresh cycle already holds and without a database query per frame. Three duplicated footer implementations were replaced by one shared builder
- New task statistics view with a time-range selector, activity heatmap with streaks, token trend with its peak, and ranked per-project rollups. The previous cost, success-rate and budget charts remain, on the `v` toggle
- `aid retry` resumes a task whose worktree was pruned by auto-GC: it recreates the worktree at the branch tip instead of refusing, so an agent's own committed work is no longer uncontinuable. The guard that prevents orphaning real commits is unchanged
- Tests no longer mutate process-wide state. Seven dispatched runs reported unexplained environment failures that never reproduced in a normal shell; the cause was our own tests setting `HOME` and credential variables for the whole process, so parallel isolation tests resolved inconsistent homes. HOME, credentials and GitButler detection now use thread-local test seams
- End-to-end tests no longer inherit the developer's repository configuration from the working directory: nine e2e files set a temporary AID_HOME but ran with cwd at the repo root, so every dispatched task inside a test picked up this repo's own verify command
- The first-token budget can now be set from the CLI, per agent, or in project config
- `docs/kept-branches.md` records why five branches are kept unmerged and why five others were dropped, including one that had already fixed a bug we re-diagnosed from scratch


## v10.23.0 (2026-08-12)
- Build artifacts now belong to the task that created them: sandboxed agents write the configured shared target dir instead of silently copying it into system temp, and aid reclaims what a finished task owns rather than guessing ownership from directory names
- Sandboxed agents can write the configured `CARGO_TARGET_DIR`: codex receives the effective target leaf as a writable root, and aid creates that leaf when seeding is skipped, so builds land in the shared warm cache instead of falling back to a per-worktree copy under the system temp dir that nothing ever reclaimed
- A dispatched task no longer poisons host build tooling: `CARGO_HOME` and `RUSTUP_HOME` now point at the real host paths while `HOME` stays isolated, so a persistent sccache server can no longer record a task-scoped rustc path that dies with the task and breaks every later build on the machine
- `aid clean --worktrees` reclaims what a terminal task owns — its branch target dir, its sandbox fallback target dir, and its isolated task home — driven by task records. A directory that cannot be attributed to a terminal task is never deleted, and a task whose worktree is still live is never in scope
- Reclamation reports before it removes: every category prints measured sizes and a total, counting each inode once so hardlinked seed artifacts are not double counted
- `aid hook session-start` prints a one-line reclaimable-space hint above a 500 MB threshold, bounded to keep session start under a second. A truncated scan says so and points at `aid clean --worktrees --dry-run` for the exact figure, instead of dropping silently or reporting the threshold as if it were the total
- Cleanup can never remove a cargo target root: branch targets always resolve under the root, and a safety invariant rejects the root itself at every removal site
- `aid merge --force` records the real verification status on the task instead of a stale value read before verification ran, and the override stays visible in `aid show`
- Rate-limit hold tests are clock-independent, replacing hardcoded dates that had begun failing permanently


## v10.22.0 (2026-08-10)
- Task completion now follows process facts, structured agent protocol events, and explicit caller contracts instead of response length, prose shape, or prompt-wording guesses
- Codex exact answers such as `ok` remain successful when a non-empty final message follows the last work event, with end-to-end regression coverage for short delivery
- Verification uses command exit status directly, treats execution failures and timeouts as inconclusive infrastructure outcomes, and no longer reclassifies failures from output keywords
- Explicit result files remain enforceable artifacts, while auto-generated report paths, hollow-output observations, and ordinary model prose cannot silently fail a completed task
- Agent result parsing, quota handling, judge verdicts, checklist responses, model health, skill injection, and smart routing now use explicit contracts without invented defaults or prompt-length thresholds


## v10.21.0 (2026-08-10)
- `aid steer` no longer kills the task it steers: a PTY write that fails is recorded as an undelivered message instead of ending the run, and the agent's own exit decides the outcome again
- Steering, replying, responding and unsticking now refuse up front for agents that cannot read stdin, rather than queueing a message nothing will ever consume
- `accepts_interactive_input()` is a required agent capability, so a new agent must answer the question instead of inheriting a wrong default; `accepts_idle_nudge()` derives from it, and custom agents declare `interactive_input` in their TOML
- Codex dispatch selects its approval flag from the installed CLI version (`--full-auto` before 0.147.0, `--approve-for-me` from 0.147.0) and validates it during preflight
- An unreadable Codex version or an unreachable `codex exec --help` no longer blocks dispatch; aid warns and proceeds rather than treating an unknown as a contract violation
- Task summaries and judges diff against the task's own baseline instead of the previous repository commit, so a no-op task stops borrowing someone else's changes
- A cascade with no recorded worktree, branch or repository keeps the caller's directory instead of aborting the run
- Preflight resolves the agent binary and its capabilities through injectable seams, which took the binary test suite from ten CI failures to zero


## v10.20.0 (2026-08-10)
- A task's judgment is now separate from its lifecycle. `TaskStatus` answers what stage a task is in and whether it was integrated; `VerifyStatus` answers what verification said; a derived `TaskOutcome` answers whether the work succeeded, and it is the only thing any consumer asks. `Verified` and `Delivered` are the only successes — `Unverified(TimedOut | Infrastructure | NoResult)` is inconclusive and `Broken` is a verification failure. One exhaustive derivation, a 120-cell literal golden table over the whole `TaskStatus × VerifyStatus × verify-required` product, and an allowlist wherever success is derived, so a new variant on either axis is a compile error rather than an inherited default.
- Delivered work whose verification failed is no longer counted as a success. Measured on the live store, 378 rows were `done`/`merged` with a failed verification and 87 more had a verify command configured and no result recorded; every counter, gate, chart and webhook read all of them as success. Agent success rates move accordingly — codex 75% to 69%, agy 68% to 60%, mimocode 46% to 38%, commandcode 27% to 9% over 30 days — and `aid advise` routes on those numbers.
- Verification that could not answer is no longer blamed on the change. `VerifyStatus::InfrastructureFailure` classifies a verify run that died on tooling rather than on the code, which is what marked eight tasks FAILED on 2026-08-08 when sccache died after their agents had run the suite green. Tooling noise alongside a real compiler or test diagnostic still fails the task; container-only markers stay gated on containerized runs, and a configured verify command that does not exist stays a loud failure.
- `aid merge` refuses a task whose verification failed or was inconclusive, for single, group and GitButler lane merges alike. `--force` is the explicit override and records why. The group path previously checked only the task status and did not even warn.
- `aid watch --wait` returns a non-zero exit when a task did not succeed, instead of exiting 0 for every terminal state, and it keeps waiting while verification is still running rather than settling on a task mid-verify. A configured verify command now records `Pending` from dispatch, so there is no window in which a verifying task looks like one with no result.
- Exit codes became an allowlist: only outcomes that are success exit 0, rather than everything except an explicit failure. A `Done` task with a timed-out verification used to exit 0.
- Board rows, `aid show`, the task detail and the TUI carry a verification tag only when verification has something to say — `VFAIL`, `VTIMEOUT`, `VINFRA`, `VNORESULT` — decided in one place. A running task and a task that never had a verify command carry none.
- MCP task views, task hook payloads and webhooks gained `outcome` and `verify_status`. Existing fields keep their meaning; consumers deciding whether work succeeded should read `outcome`.
- `aid batch --wait` prints its summary and archives the batch before reporting failure, and a failed serial retry no longer abandons the remaining retries. Failure is an exit code, not an early abort — the moment a task fails is when the summary naming it matters most.
- Codex session resume survives across runs: the durable Codex home is isolated from wrapped runs, background runs stay fresh, a missing session rollout is caught in preflight, and the resume fallback is recorded. Resume matching and model attribution matching are separated, so attribution's tolerance no longer loosens resume's strictness.
- The delivery guard stops false-failing short commit follow-ups. The length floor is waived when the task actually produced a diff, keyed off `HEAD`/`start_sha` and a dirty tree rather than `--read-only`, so audit runs that omit the flag still owe a substantive final message.
- A declared budget is a preference, not a dispatch gate: one shared budget-to-model rule keeps unknown-tier catalogs such as grok selectable as a last resort, and no preferred tier matching warns instead of refusing. Free and Cheap tiers are pooled and priced lowest-first, so opencode no longer prefers a paid cheap model over a free one in an allowed tier.
- `default-skills/aid-guide` documents all of the above.


## v10.19.0 (2026-08-09)
- A held route that the provider itself reports as available is no longer held. aid's quota knowledge was entirely after-the-fact text parsing of a refusal message, so `~/.aid/rate-limit-codex` kept codex out for two days on a stated `Aug 11th, 2026 2:23 PM` while the account had used 0% of its weekly window. aidbar has been probing that number the whole time and aid read none of it. Dispatch now consults the aidbar snapshot cache, and releases a marker only when the snapshot is newer than the marker file and every reported window has headroom.
- A percentage never releases a hold only a person can end. opencode refused at $19.37 of a $20 window, so that window's own 100% is not where the wall is: a `hold: manual` marker, or a refusal whose text requires rereading, stays held no matter what the snapshot says. Absence of evidence is not availability either — a missing probe, an aidbar error, a stale snapshot, and an unmapped provider all leave the marker in force.
- Buffered agents are no longer reaped while they are working. grok and agy write nothing to the PTY until they exit, and the idle watchdog measured PTY bytes alone: all five of grok's silent `exit_code IS NULL` failures since v10.10.0 were aid killing a live process with tools mid-flight, and an agy run died the same way with a 51KB log still growing at the kill instant. `cad6e02d` had taught the first-token detector and the orphan reaper to check agent-log growth; the idle path and the warn/nudge ladder now ask the same question through the same helper. The ladder does not touch the reaper's clock, so a buffered agent that logs steadily without progressing still dies on time.
- codex runs record which model actually ran. All 1257 codex tasks in 30 days carried `observed_model: null` because the `codex exec --json` stream aid captures has no model field. It is in codex's own rollout file, and aid already held the join key: the stream's `thread_id` is the tail of `sessions/<Y>/<M>/<D>/rollout-<ts>-<thread_id>.jsonl`, whose `turn_context` line names the model. Unknown still stays null — no rollout, no `turn_context`, or no model key yields null rather than the model that was requested.
- Investigation and audit records for the above land in `docs/`.


## v10.18.0 (2026-08-09)
- A route aid already knew was held is no longer dispatched. `aid run codex` against a marker stating a three-day outage used to spawn codex anyway, collect the refusal four seconds later, record a FAIL, and only then cascade — nine times in one day against a hold recorded at 02:39. Substitution now happens before dispatch: no task row for the agent never run, the warning and a task event both name `aid config clear-limit <agent>`, and `--declared-urgency background` still keeps the agent you asked for.
- A substituted route carries none of the held route's context. `switch_agent` drops both the model and the session id when the agent changes, and every site that renames an agent — cascade, `aid retry --agent`, batch retry, and each racer in `--best-of` — now goes through it instead of re-deriving the rule. Previously `--best-of` handed every competing CLI the same session token.
- Quota state is visible where the agent is chosen. `aid agent list` gains a STATUS column, shown only when something is actually held. A model-group hold reads as PARTIAL rather than as the agent being down, so cursor with its premium pool exhausted is still dispatchable on `auto`. `aid agent quota`, `aid agent list` and the agent JSON API now agree, and custom agents appear in all three.
- aid no longer invents a reset time it never observed. A hold that only a person can end reads as `held until cleared with aid config clear-limit <agent>` instead of the fabricated `resets ~1h`, and the command it prints resolves through the same function that decides the marker file — so the hint can no longer name a different agent than the one held.
- Each custom agent gets its own rate-limit marker. Every custom agent previously shared `~/.aid/rate-limit-custom`, so one hitting its quota held all the others down and clearing one cleared them all. Built-in marker paths are unchanged, and the reaper's blanket skip of custom agents — a workaround for this bug — is gone.
- A buffered agent survives the first-token budget on the strength of the log it writes. grok emits nothing to the terminal until it exits, so every run past 180 seconds was reaped as hung; the same rule already existed in the orphan supervisor and had never reached the live watcher. A run that writes no bytes anywhere is still killed on time. The idle budget is not yet covered by this: it still counts progress events only, so a buffered agent quiet for the full idle window (default 600s) is still reaped — raise it with `--idle-timeout` until that is fixed.
- An unresolvable `--cascade` entry is an error rather than a silently skipped one, and custom agents are valid cascade targets in both `aid run` and `aid batch`.


## v10.17.2 (2026-08-08)
- aid was killing healthy agy runs. It invokes `agy -p <prompt> --print-timeout 24h`, and print mode emits nothing on stdout until a turn completes — so agy's time-to-first-byte is its first-turn latency, and aid reaped "zero progress since spawn" on the 180s first-token budget. The two settings contradicted each other: aid granted agy 24 hours and killed it after three minutes. Any agy task whose first turn ran past 180s died, deterministically.
- aid now hands agy a per-task log path and the orphan reaper watches that file alongside the transcript, so an agent that is streaming from the model instead of writing to stdout reads as alive. Replaying the run that prompted this: its log last grew 150s before the kill, inside the budget.
- Watched bytes only count when written at or after the task started. An `agent.log` left by an earlier attempt on the same task id used to count as progress by merely existing, quietly moving a spawn that produced nothing off the first-token budget.
- The log path is handed out only where the wrapping is known — never for sandboxed or containerised runs, whose guests cannot write a host path — so no agent adapter has to reason about isolation.
- Known limit, stated in the code rather than papered over: a process looping forever while appending looks identical to one doing work. No byte-level signal separates them; max-duration and the hard cap remain the bound on such a run.


## v10.17.1 (2026-08-08)
- A task that committed cleanly could still be recorded FAIL with "Configured verification did not run: dirty worktree rescue dispatched retry before verify". The dirt was aid's own: an agent had run `git add .aid-lock`, so aid's lease file became tracked, and aid clearing that lease at task end showed up as ` D .aid-lock` — which the dirty gate read as the agent leaving work behind. Rescue already ignored the file; the gate downstream did not. Both now ask the same question.
- Creating a worktree adds `.aid-*`, `aid-batch-*` and `result-t-*` to the repository's local `.git/info/exclude`, so aid's runtime files never become tracked in the first place. The file is never committed and the repository's `.gitignore` is left alone. (A per-worktree `info/exclude` does not work — git does not read it — so the entries go to the common directory and apply to the whole clone.)
- A porcelain rename names two paths on one line. Judging such a line by its destination alone would have let `R src/lib.rs -> result-t-abcd.md` erase a real file from the retry gate, the data-loss assertion, the reaper and stop; a line now stops counting only when every path on it is aid's.
- The aid-owned test is narrower than the `git add` exclusion list on purpose: over-excluding a `git add` only leaves a file uncommitted, while over-matching here makes real work stop counting as uncommitted at all. A user's own `result-summary.md` is theirs; only `result-t-*` is aid's.


## v10.17.0 (2026-08-08)
- A dashboard was delivered and the reviewer concluded nothing had been built. Both halves of that were aid's doing, and both are fixed here.
- The dirty-worktree rescue ran `git commit --amend` whenever a HEAD existed, so it folded an agent's work into whatever commit happened to be there — 14,303 lines of a delivered dashboard ended up inside the operator's own commit titled "chore: ignore aid's worktree bookkeeping files", and `git log` then showed no trace of the work. Rescue now amends only a commit the task itself created: `start_sha` known and different from HEAD. Unknown, equal, or tagged means a new commit.
- The follow-up task aid dispatched to commit the leftovers was scoped, correctly, to `start_sha..HEAD` — a two-line .gitignore — and that sliver was all `aid show --diff` showed. The task-scoped default is right and stays; what was missing was any sign the branch held more. The diff stat now says so whenever commits sit below the task's baseline.
- New `aid show <task-id> --diff --branch` widens the view to every change since the branch left the default branch. Read it before concluding a task produced nothing.
- `aid show --json` now emits `start_sha`, `final_head_sha` and `final_branch`, which it had been omitting entirely — the fields needed to tell a task's own scope from its branch's.
- The branch base is resolved to a ref that actually exists, keeping the `origin/` prefix `merge-base` needs in a clone with no local default branch, instead of falling back to the literal name "main". When no base resolves, `--branch` says the branch view is unavailable rather than labelling an empty diff "whole branch".


## v10.16.0 (2026-08-07)
- A quota refusal is now attributed to the CLI that spoke it, not to any text that happened to contain a needle. Four false holds were written on this machine in one afternoon, each from something the model wrote or a tool printed: a cursor audit quoting a test fixture, a row of that audit's own markdown table, its grep command line, and a claude agent's failed-edit error — that last one held claude out of rotation for a day while it was editing the very test meant to prevent this. Detection reads the part of a run's output the CLI itself produced; what the model writes arrives inside a field the CLI opened and can no longer promote itself into testimony about the provider.
- The rule states what it cannot catch instead of implying it catches everything: an agent whose CLI prints its refusal as bare stdout alongside the model's answer has no structural split, qwen reports an exhausted plan in the same slot its model fills, and a wording nobody has captured stays undetectable.
- A verification that ran out of time is no longer recorded as one that failed. `VerifyStatus::TimedOut` is its own outcome: the wall-clock cap says nothing about whether the change under test is broken, and five parallel audits queuing on one cargo build lock were being reported as five failed tasks.
- A read-only task is no longer verified. It changes nothing, so the project's default verify command had nothing to exercise and cost a full build per task. An empty diff is deliberately *not* a skip — "the agent delivered nothing" is a delivery fact, and the configured verify must still run against the tree.


## v10.15.0 (2026-08-07)
- A quota refusal is now held by what actually ends it, not by a guessed number of minutes. Three classes replace the single cooldown: a stated reset time, a hold only a person can end (a spent balance, a monthly cap), and a bounded cooldown for a refusal that names nothing. Before this, a message with no stated reset fell back to a five-minute window, so the least recoverable refusals — grok's spent balance, copilot's monthly quota — expired fastest, and aid resumed dispatching into an account that could not serve.
- Cursor's premium pool and its `auto` tier are metered separately. Cursor's live refusal ("You're out of usage. Switch to Auto") matched no signature at all, so three tasks died against a route aid still reported as healthy; it now marks the tier the refusal names and leaves `auto` dispatchable. Copilot's structured `quota_exceeded` and grok's `usage balance exhausted` are recognized for the first time.
- `aid run` no longer walks into a route it knows is out, and no longer diverts away from one that has recovered. The dispatch gate keyed on a marker carrying a recovery time, which both let human-ended holds through and kept diverting for a time that had already passed.
- `aid config agents` reports the state it actually computes. An expired marker was rendered as "rate-limited" from its stale text, and grok — absent from the catalog entirely — never appeared at all, which also meant `aid config clear-limit all` skipped it and `aid advise` could never recommend it.
- A dispatch that cannot run is refused before the task row exists. `aid run` accepted a task, returned, and only then died in the background worker on an unsupported flag combination or a missing agent binary; the caller believed a task was running.
- A task whose agent process never started now ends in a terminal state. t-0132d608 recorded its spawn failure and stayed `running` for hours: phantom work on the board, a `watch --wait` that never returns, and a failure counted as neither success nor failure.
- grok is a usable route again. Our own global Stop hook told every headless grok run to ask the boss first, and `hiboss ask` blocks for a human who is not there — so grok wrote zero bytes and was reaped twenty minutes later, reported as an agent hang. Its dispatch now refuses that gate by policy.
- A buffered agent that has produced nothing since spawn is reaped on the first-token budget instead of twice the idle timeout, keyed on bytes observed rather than events counted — buffered agents emit no incremental events at all, so counting them killed healthy runs and spared silent ones.
- "Missing final delivery" no longer overwrites the real cause of a failure. A run refused for quota in seven seconds, or one that never started, was reported as having failed to deliver a report. The delivery assessment is still recorded; only the diagnosis defers to the terminal cause that was already known.
- `aid --version` carries the build's git describe and dirty flag, and says so plainly when there is no git metadata rather than looking like a clean release build. Eight times in one day a fix was verified against a binary from another branch.
- aid stops committing its own bookkeeping into user branches. `.aid-lock` and `.aid-verify-deps-state` were being staged by three separate `git add` sites; the exclusions are now shared, cover nested paths, and deliberately do not exclude files a repo legitimately tracks under `.aid/`.


## v10.14.0 (2026-08-07)
- An agent on the buffered path had its quota refusals ignored entirely. `record_quota_exhaustion` — the anchored-signature machinery v10.12.0 was built around — ran only from the streaming and PTY watchers, and `watch_buffered` called neither. Two built-ins take that path (`agy` and `grok`, both declaring `streaming() = false` and `needs_pty() = false`), so for them a real outage was detected only by the coarser stderr and log scan that the anchored rule exists to replace. The buffered watcher now runs the same detection with the same three outcomes and the same clear-on-success rule. This was found by a cross-audit asking why the fix in front of it targeted a state that could not occur.
- A per-model-family rate-limit marker is cleared by a success on that family and by nothing else. For a provider that meters families separately, exhaustion writes `rate-limit-<agent>--<family>` while every success path cleared only `rate-limit-<agent>`, so the family stayed dead until someone deleted the file by hand. Clearing every marker at once is still available and is now reachable only from `aid config clear-limit`, the one caller that means it. Both halves were unreachable in production until the buffered path above began writing those markers at all.
- A quota refusal is no longer missed because the scan window opened in the middle of it. The window sliced the last bytes of output at a raw offset, cutting a refusal line in half so its anchored signature stopped matching. It now begins at a line start and spans 64 KB rather than 4 KB, because an agent that prints more than 4 KB of diagnostics after a refusal pushed the refusal out of the window entirely. The rewind to a line start is itself bounded to one extra window, so output containing no earlier newline cannot turn every task completion into a full-buffer scan. An earlier attempt at this alignment moved *forward* to the next newline instead, which dropped a whole line and was a regression for any refusal longer than the slack; both of its tests built input under the threshold and never reached the branch they claimed to cover.
- A task that produced a report is no longer recorded as having produced nothing. The message extractor dispatched on the top-level `type` field, so a CLI that wraps its stream as `{"type":"event","event":{…}}` matched no case; the fallback then kept only lines that fail to parse as JSON, which for an all-JSON stream leaves aid's own terminal sentinel as the entire output — 42 bytes. Measured on two real cross-audits: one ran 52 minutes and its report had to be recovered by hand from a 155 MB transcript, the next was recorded FAILED by the delivery guard while its transcript held the finished report.
- When no arm matches at all, aid says so instead of writing the sentinel. The notice names the agent — taken from the task record, never inferred from a field in the stream — quotes a sample line, and points at the transcript, and the delivery guard reads it as evidence of work rather than its absence. A file containing nothing but that sentinel is no longer returned as a task's output.
- Streaming text deltas are assembled into whole messages and thinking deltas are dropped, which `cursor` already did and `copilot` had a third copy of. A residual case is filed rather than papered over: when aid recognises part of a stream but not the envelope the deliverable arrives in, the report is still lost silently, and the share-based heuristic that would catch it needs a threshold measured against real logs first.


## v10.13.0 (2026-08-06)
- A dispatched agent no longer reads the orchestrator's own agent-instruction files. A CLI discovers `~/.claude/CLAUDE.md`, `~/.claude/settings.json` and the user-scope skill and sub-agent definitions from `$HOME`, so every agent aid dispatched was handed this machine's operating instructions — including the section telling it to delegate work, which one agent followed by dispatching a sub-agent of its own and then blocking for ten minutes waiting on it, and a notification protocol another used to ask the operator a question and wait for an answer. aid injects none of this; the CLI finds it, so the fix is at dispatch time. Each task now runs with its own `$HOME`: a directory of symlinks to the real home with the instruction surfaces removed. Measured with `grok inspect` in an empty directory — 71 user-scope skills before, 21 after, which is the bundled set that ships with the CLI.
- Where a directory mixes the orchestrator's instructions with a CLI's credentials, the masking is per entry rather than per directory. Denying `~/.claude` wholesale broke `aid run claude` outright, because that is also where the Claude Code CLI keeps its own credentials — a cross-audit caught it before release. `.claude` is now materialised as a real directory whose children are symlinked except the instruction-bearing ones: `CLAUDE.md`, `settings.json`, `settings.local.json`, `.mcp.json`, `skills`, `agents`, `commands`, `plugins`, `hooks`, `tools`, `rules`, `workflows`, `memory` and `plans`. Verified by running rather than by reading: `claude -p` exits 1 with "Not logged in" under the wholesale denylist and exits 0 under per-entry masking.
- Isolation fails closed. Every step of building the isolated home — removing a stale one, creating the directory, reading the real home, each symlink — now propagates its error with the offending path in it, and no `$HOME` is exported unless the directory was built as intended. When `HOME` is unset the real home is resolved from the passwd entry rather than substituted with an empty directory, which is what an orchestrator started by launchd or cron would otherwise have handed every agent.
- A containerised run never receives a host path as `$HOME`. `exec_in_container` forwarded every environment variable verbatim, so the isolated home — a path that exists only on the host and is never mounted — arrived as the container's `$HOME` and every `$HOME`-relative write failed. The wrapper now drops any forwarded `HOME` and sets `HOME=/root`, where the agent's configuration is actually mounted. Dropping it before setting it means the fix does not depend on which of two duplicate `-e` flags a container runtime happens to honour, a question nobody had answered.
- The rule that a refusal in text the agent itself wrote counts only against that provider's own anchored template now applies everywhere such text is scanned. v10.12.0 established the rule for the completion buffer and missed two paths: every parsed streaming event, and the fallback that scans the whole task log when stderr says nothing. It was caught live — a task was marked rate-limited because its own tool-call line read `completed: grep clear_rate_limit_if_stale|marker_path`, which locked that provider out of routing in the middle of a session. Structured error envelopes and stderr keep their existing sensitivity; those are channels the agent does not author, and each of the six refusal shapes this repo has captured still reaches a marker.
- A unit-test run can no longer mutate the developer's live `~/.aid`. A `cfg(test)` assertion refuses to resolve a rate-limit marker path against the real home when no test-local home is active, and it exposed nine further test files reaching outside their fixtures, all now isolated. Its limits are documented where it is defined: it catches same-thread calls through `marker_path`, and it catches neither a call on a spawned thread — a panic there fails no test — nor any access that does not go through that function. The vanishing-marker report that prompted it is therefore still open, and the guard does not claim to close it.


## v10.12.0 (2026-08-06)
- A self-hosted model endpoint is now a route aid can describe. A BYOK agent pointing at Ollama on a LAN box reported `provider = unknown` and `egress = third-party` — the same tier as OpenAI — and inherited opencode's rate-limit marker, so the one route that cannot be exhausted went dead whenever opencode Zen ran out of balance.
- `EgressTier` gains a private-network tier for RFC1918, link-local and IPv6 ULA endpoints and for mDNS suffixes. `--egress local` is unchanged and still admits loopback only: widening an existing safety flag would have silently sent prompts to a LAN host for callers who asked for same-machine. The new tier has its own opt-in, `--egress private-network`. Host classification parses the host as an IP first and falls back to a DNS suffix, never a leading-character test — an earlier round of this work classified `fc2.com` as the operator's own network.
- Provider identity for a custom agent is declared in the BYOK manifest and carried into the generated agent TOML, never inferred from a hostname. An absent declaration stays `unknown`.
- A custom agent that declares its own `base_url` no longer inherits opencode's rate-limit marker.
- `aid byok probe` no longer reports a capable model as unable to call tools. It ran thinking models on a 128-token budget, which they spent before emitting a call. Measured against Ollama qwen3:4b: 128 tokens gives `finish_reason: length` and zero tool calls, 2048 gives a correct call. `length` is now its own inconclusive outcome (exit 3) rather than a negative.
- aid no longer marks a successful task FAILED because the agent wrote about rate limits. Quota detection matched bare substrings — `rate_limit`, `credits`, `429`, `rate limit` — anywhere in the agent's own output. On 2026-08-06 that failed two successful tasks and locked cursor out of routing twice: once on an audit report's paragraph about Aave price oracles, once on the fixing agent's own sentence listing which refusal templates it had preserved. Two earlier fixes narrowed where the scan looked; a report's conclusions live in its tail, so tail-only scanning made reports more exposed, not less.
- A refusal in assistant-authored text is now recognised only by its provider's own anchored template. Generic signals — 429, 402, `rate limit`, `too many requests` — count only on a channel the agent does not author: a structured error event, stderr, or an HTTP status line. Providers whose refusal wording has never been captured (claude, grok, commandcode, custom) are undetectable on the prose channel and are reported as such rather than guessed; all agents remain covered on the non-agent channels.
- Detecting an outage, marking the provider, and failing the task are now three separate decisions. A run that delivered a report and also hit a refusal keeps its Done status while the provider stays marked, so routing avoids it.
- A rate-limit marker written during a run now survives that run's success. `handle_done_postprocess` cleared the marker on every completed task, running after the watcher and erasing an outage microseconds after it was recorded. Only a marker that predates the run is stale.


## v10.11.0 (2026-08-06)
- A custom agent now declares a route aid cannot otherwise reach — a different CLI, or a different provider and model behind a wrapper — and nothing else. Eleven of the seventeen definitions on this machine were personas over a route aid already had: they ran droid, codex or agy with nothing changed but a strengths list and a capability table. A fork like that inherits none of the adapter it copies. Measured on droid: the built-in sends `exec --output-format stream-json --skip-permissions-unsafe`, while four forks sent the bare binary, which opens droid's interactive TUI and asks "Trust this folder?" on a worktree path that is new on every dispatch — so droid's per-path trust store can never hit and the task idles at the prompt until it is reaped. Forks also report `provider = unknown` while spending the built-in's quota, and score on a second capability scale that cannot be compared with the first.
- The agent registry refuses a definition whose command is a built-in's binary, and the error names the two supported replacements: `--skill` for a persona on a real route, `delegate_to` with `forced_model` for a different model on a built-in CLI. `built_in_binaries()` is now the single source of truth that both the PATH preflight and this guard read, so a new agent cannot be reachable by one and invisible to the other.
- Codebuff support is removed entirely: the adapter, the enum variant, the capability and pricing rows, the sandbox and container wiring, the Node plugin, and the documentation. Historical references in the changelog and in two incident comments are left as the record they are.


## v10.10.0 (2026-08-06)
- `aid build` no longer reports a run that compiled nothing as success. `finished: 0 errors, 0 warnings, 0 units compiled` reads as a clean build and is what actually misled an agent into believing its tests had run; raw cargo exits 101 loudly for the same invocation, so the silence was the wrapper's. An invocation that matched no targets now fails and says so, while a genuinely cached no-op build — everything fresh, cargo exits 0 — is still reported as the success it is. Cargo's own exit code is preserved either way.
- Working agents are no longer reaped as hung. The idle clock advanced only on output aid could parse into an event, so for a CLI whose output it cannot parse the clock never advanced at all and the reap was guaranteed for any task over 600 seconds regardless of real activity: one agent wrote 448 lines across 11 files while aid captured 87 bytes and killed it. Raw output that carries text now counts as progress; pure terminal-control noise, aid's own idle nudges and their PTY echoes still do not, so a silent or wedged process is still reaped.
- `aid retry` on a STALLED task now supersedes that task's own run instead of being refused by its own worktree lease. The old error named the stalled task as the conflicting holder and told the caller to "use separate worktree names for parallel tasks", sending them looking for a second task that does not exist. The retry stops the prior worker first and refuses only if it cannot actually be stopped — it never enters a worktree that still has a live process, and a genuinely rival task is still refused.
- A `--worktree` dispatch no longer warns that a code agent without `--dir` may be unable to write files. The check looked only at `--dir` and never at `--worktree`, so the dispatch form the guide tells callers to prefer always was the one aid complained about.
- This repository's own `.aid/project.toml` is valid again. It carried `aid_gc = "auto"`, a setting aid removed and deliberately rejects, and because the config denies unknown fields the whole file failed to deserialize — leaving profile, team, verify command, budget, six rules and a fourteen-entry knowledge index silently unused on every dispatch from this repo. It now also declares `skills = ["implementer"]`, which since v10.5.0 is the only way a project gets a default skill.
- Three tests no longer read the developer's own `.aid/project.toml`. They passed for months only because this repo's project file was the broken one above; `effective_skills` grew a seam that takes the project default as a parameter, and two batch fixtures now declare the task profile they always needed.


## v10.9.0 (2026-08-06)
- Added: `aid test` — a test run whose result can be trusted. A filter matching zero tests is now an error naming the filter (`cargo test -- <typo>` runs nothing and reports `ok` with exit 0); a run that produced no test targets fails instead of looking fine; the tests that actually ran are listed rather than only counted, so you can confirm the ones you just wrote were among them; and failure output is compacted to the panics and assertion diffs. `--test` selects an integration-test target and says so — it is not a name filter, and conflating the two is what made the first attempt pass its unit tests while failing on the first real invocation. `--isolated` gives the cargo child a temporary `AID_HOME` so a test run cannot read or pollute `~/.aid/`.
- Fixed: the TUI selection jumped to a different task whenever a new one appeared. Selection was a positional index and a refresh replaced the whole list with only a length clamp, so a newly created task took index 0, everything shifted down, and the highlight — plus the events pane below it — silently moved to another task. Selection now follows the task's identity across a refresh, and falls back to a nearby index only when the selected task is genuinely gone. `tree_selected` had the same defect and now anchors on its node identity.
- Fixed: a finished task rendered grey in the default TUI view. `ui_helpers::status_style` painted Done/Merged as grey while the identically-named `dashboard::status_style` painted it green, so which colour a completed task got depended on which view you were in — and `aid watch --tui` opens the grey one. Success is green in every view now. The duplication that allowed the two to diverge is filed as wi-71cf.
- Fixed: detail scroll offsets could run past the end of the content, and completed rows were dimmed harder than running ones, which made a successful task read as spent.


## v10.8.0 (2026-08-06)
- Fixed: every `grok` task was recorded as failed, with its model, cost and token count discarded. `finalize_buffered` appends aid's terminal sentinel to the captured buffer before `parse_completion` reads it, so requiring the whole buffer to be one JSON document failed on every run — an echoed idle nudge was a second contaminant. The stopReason guard below it never ran in the cases it was written for. grok's recorded success rate, its `aid stats` figures, its `aid advise` history score and every cascade decision involving it were reading a constant.
- Fixed: a cascade to a different agent carried the old CLI's model with it. codex's `gpt-5.6-sol` reached agy, which refuses it by listing its own Gemini models. v10.5.1 shipped as "dropped in all three switch paths" but covered only the hung-retry cascade, batch retry and the model self-heal — it missed four sites including both cascades in `run_lifecycle`, which is the path a quota failure actually takes. The rule now lives in one `switch_agent` function that all five sites call.
- Fixed: an unknown model's cost was recorded as `$0.00` rather than as unknown. aid now reads a normalised price feed (428 canonical models) with the built-in matcher as its offline fallback, and distinguishes four states — priced, included in a flat-rate subscription, matched offline, and unknown. No path renders an unknown model as `$0.00` or "free". The feed is refreshed out of band; the dispatch path never touches the network.
- Fixed: an agent name this binary cannot parse became `custom` with the real name discarded, so the board showed `custom/unknown/unknown` and which agent had run was unknowable. The unparsed string is now kept; a genuine custom agent's configured name still wins.
- Added: `--model` is validated against the target CLI's own served list (grok, codex, agy, cursor, qwen) rather than aid's catalogue. Unknown means allowed — a CLI that cannot be queried never blocks a dispatch — and `cursor --model auto` keeps working.
- Added: `--egress local|any` declares data egress separately from `--rigor critical`, which no longer restricts which route may run. Egress is decided by the provider, not by a per-CLI constant: `codex` was labelled "local" while its provider is `openai-chatgpt-plan`, and on one day codex, oz and codebuff were all unavailable at once, stranding critical work for a reason unrelated to trust.
- Added: Command Code (`commandcode`) as a built-in agent — one billing entity reselling 52 models across Anthropic, OpenAI, Google, xAI, Meta, DeepSeek, Moonshot and Z-AI. Write runs pass `--yolo`, read-only runs `--permission-mode plan`, and its `model_request_start` event gives real model attribution.
- Fixed: two unit tests read the developer's live `~/.aid/` — the critical-rigor advise test asserted against whatever quota markers the machine happened to carry, and the pricing tests against a real cached price feed. Both now run under an isolated `AID_HOME`.


## v10.7.0 (2026-08-06)
- Fixed: `grok` write runs cancelled their own edits and still billed. aid passed no approval flag, and in headless `-p` mode grok renders no prompt — it abandons the tool call, reports `stopReason: "cancelled"` and exits 0. Measured: a one-line file edit left the file untouched and charged $0.045; a 32-turn dispatch burned $1.04 and delivered nothing. `--permission-mode auto` and `dontAsk` behave identically; write runs now pass `--always-approve`, and read-only runs keep `--permission-mode plan` and are asserted never to carry blanket approval.
- Fixed: a quota failure that produced nothing was recorded as Done and suppressed the cascade. `rescue_quota_failed_task` rescued on "verify passed" alone, but on an untouched worktree `cargo check` succeeds precisely because nothing changed — one oz task was stored `status=done` with `exit_code=1` and its `--cascade` never ran. The guard now asks whether the agent produced anything, using worktree-local signals only: untracked files, HEAD versus the SHA recorded at dispatch, and `git diff HEAD`/`--cached`. Event count is deliberately not used — it is not evidence of work in either direction.
- Added: `aid`'s task views name the execution route as the three things it is — CLI, provider, model — instead of one opaque agent name, and mark how the model was attributed. An unknown model stays the literal "unknown"; a model aid asked for and a model the agent confirmed stay distinguishable.


## v10.6.0 (2026-08-06)
- `aid hook session-start` and the official guide now state what the dispatcher owns rather than repeating a command list available from `--help`. The session-start text is injected into every session, so it is the one place a caller reliably reads.
- It leads with what aid refuses to guess: declare the task profile, declare `--skill` because aid picks none, declare `--kind` to narrow the injected toolbox because omitting it describes every tool. Undeclared is stored as null, not inferred.
- It states the two routing rules learned by breaking them: a route is `<cli>/<provider>/<model>` and one exhausted route says nothing about another provider reaching a model of the same class; and never dispatch to a weaker model on the provider pool the caller is already running on, because a different provider is delegation while the same pool for a worse model is waste.
- It documents a hazard that is easy to misdiagnose. aid snapshots a directory's dirty paths once, at dispatch, and excludes them when rescuing an agent's uncommitted output — so edits made before dispatch are protected, and edits made during the run are not, being indistinguishable from the agent's. The rule is not "commit before dispatching" but "do not edit a directory an agent is working in"; `--worktree` puts the agent somewhere else entirely.


## v10.5.1 (2026-08-06)
- Fixed: `aid run --dry-run` left a phantom failure behind. A dry run builds a real task row to resolve the prompt and then returns without dispatching; left in `pending`, the background reaper found it ten minutes later and recorded "Task timed out in pending state after 602s (reason: unknown)" against an agent that was never invoked. Dry runs now end as `skipped`.
- That was corrupting routing, not just the board. `agent_success_rates` counts `done|merged|failed` and is what `aid advise` weights recommendations with, so every dry run quietly lowered an agent's score. Sixteen phantom rows accumulated in one day; agy's 30-day success rate read 73.7% where excluding only those rows it is 79.7%. `skipped` is excluded from both the reaper and the success-rate queries.
- Fixed: a model outlived its route. A codex task on `gpt-5.6-luna` failed, cascaded to agy, and carried codex's model with it; agy refused by listing its own models. A model name means something only inside one CLI, so it is now dropped wherever a derived dispatch changes agent — the cascade, `aid retry --agent`, and batch retry's rate-limit fallback. A same-agent retry still asks for what was asked before.
- Fixed a test that read the machine's live rate-limit markers and so took a different code path depending on whether codex happened to be exhausted at that moment. It now runs against an isolated home.


## v10.5.0 (2026-08-06)
- BREAKING: aid no longer picks a skill for you. `auto_skills` chose by agent kind alone and never looked at the task — every implementation CLI was handed `implementer`, gemini and agy were handed `researcher`, whatever the work was. Skills now come from `--skill`, then `--no-skill` as an explicit none, then a project default (`skills = ["implementer"]` in `.aid/project.toml`), then nothing. A project that wants the old behaviour declares it once.
- BREAKING: omitting `--kind` now describes every resolved toolbox tool instead of filtering by a guessed category. A multi-file refactor described in one tight sentence classified as `simple_edit` and received 2 of 24 tools with nothing in the output to say what had been dropped. Narrowing is opt-in: declare `--kind` and tools are filtered to that category, because omission is not a decision.
- `aid show --context` and `aid export` report the skills a task was actually dispatched with, read from its stored args. They used to re-derive them from the agent kind, which reported `implementer` for a codex task even when the caller had passed `--skill reviewer`. Tasks dispatched before skills became declared report none, which is what their record says.
- A `--tool` flag for finer selection is deliberately not included yet: it would have to thread through a 45-parameter dispatch chain, and removing the guessing did not need it — `--kind` is the caller's narrowing mechanism and already exists.


## v10.4.0 (2026-08-06)
- Fixed: `aid run --kind <category>` was accepted and then ignored. The classifier only ever saw the prompt text, so the declared kind never reached the task profile and toolbox filtering and skill auto-apply kept using the keyword guess. Declaring the kind is now how a caller stops aid from guessing which tools and skill it gets.
- Caught by using it: dispatching research about aid's own tool selection with `--kind research` still printed "Injected 2/24 toolbox tool(s) (filtered by frontend)". Accepting a declaration and then discarding it is worse than not offering the flag, because the caller believes it decided something.
- Added a regression test pinning the exact codex quota string captured on 2026-08-05, including its ordinal day suffix. If that format ever stops parsing, `is_rate_limited` silently falls back to a 300-second window and a six-day outage reads as available again after five minutes.


## v10.3.0 (2026-08-06)
- An execution route is now three things rather than one opaque agent id: the CLI that is invoked, the provider that meters and bills it, and the model that does the work. `aid advise` names the recommended route as `codex/openai-chatgpt-plan/gpt-5.6-luna`, and `aid agent list --json` carries `provider` and `metering` per agent. Agent names are unchanged — `aid run codex` resolves to a route.
- `metering` says how a provider meters, which decides what one outage implies: `account_pool` (one pool for the whole account), `per_model_family` (one exhausted family says nothing about the others), `spend_budget` (a currency budget that does not refill with time — only a top-up clears it), `subscription`, `none`, and `unknown`.
- Every provider in the table was established from a real refusal captured by this repo: codex's usage-limit page, qwen's ModelStudio token-plan base URL, agy's per-family "Individual quota reached", opencode Zen's HTTP 401 "Insufficient balance", oz's Warp log path, droid's weekly 402. Providers nobody has watched refuse are `unknown`, which is a real answer rather than a gap to fill with a plausible name.
- The change is additive. `AgentKind` is not renamed or deleted — it always was the CLI dimension carrying two extra jobs, and it appears in 203 files, so the two extra jobs were taken away from it instead of rewriting it.
- Retired a hardcoded special case: whether quota is metered per model family was `matches!(agent, AgentKind::Antigravity)`, written the day agy's per-family metering was discovered. It is a fact about the provider, so the provider table answers it now and a second such provider needs no code change.
- Removed a duplicate that had already diverged: model-family classification existed in two places with two different answers for `gpt-*`. One copy now, in the types layer.


## v10.2.0 (2026-08-06)
- A task's observed model now carries an evidence grade. `attribution_source` is `echoed` when the CLI named the model in its own output, and `confirmed_by_success` when aid passed an explicit model and the run succeeded — a CLI handed a model it cannot serve fails instead. It moves with `observed_model` and is null whenever that is.
- The second grade exists because some CLIs never name a model: codex emits 593 KB of JSONL with no model string anywhere, and agy's plain-text output has nothing to read. Without it their tasks stay permanently unknown, which starves the model-level history that routing is built on.
- Consumers take the strength they need. `aid stats` accepts either grade; an agent's learned default model accepts `echoed` only, because a model inferred from a run not failing is not evidence that model performed well.
- A router alias such as `auto` is never confirmed by success. It selects a model rather than being one, and `cursor.model = "auto"` is a real entry in `agent_config.toml`, so confirming it would put a router back in the model column.
- Fixed: models the CLI had already reported were being thrown away. `apply_completion_event` returned early unless the event was a completion, but copilot names its model on a milestone event and droid on its first `system/init` line, and neither repeats it at the end. copilot stored no model for 19 of 20 tasks while `"model":"gpt-5-mini"` sat in its log three times over; droid 14 of 15 with `"model":"claude-opus-5"` on line 0. A model announcement is now taken from any event that carries one, while tokens and cost stay completion-only since a mid-run value is partial.
- `aid show --json`, `aid board --json`, the MCP task view and the web API emit `attribution_source` alongside `requested_model` and `observed_model`.
- Human surfaces distinguish the grades: `gpt-5.6` when the CLI said so, `gpt-5.6 (inferred)` when the model was confirmed by the run succeeding rather than stated, `gpt-5.6?` when a request was never confirmed at all, and `composer-2 (asked auto)` when the CLI served something other than what was asked for.
- Known limit: `parse_event` is consumed only by the non-PTY streaming watcher, so an interactive PTY dispatch has no event stream to learn a model from and still falls back to the adapter's completion parser.


## v10.1.0 (2026-08-06)
- BREAKING: a task now records two models instead of one. `requested_model` is what aid dispatched with; `observed_model` is what the CLI reported it actually ran, and stays null when the CLI reported nothing. `aid show --json`, `aid board --json`, the MCP task view and the web API emit both fields and no longer emit a single `model`.
- Fixed: aid stored a dispatched model as if the CLI had confirmed it. Three copies of `info.model.as_deref().or(model)` let a request masquerade as an observation, which recorded the `claude` CLI running `gemini-3.6-flash-low` and `agy` running cursor's `composer-2` — both failed runs where the CLI had refused the model — and recorded `auto`, a router, as a model.
- `aid stats`'s per-model breakdown and an agent's learned default model now read the observation only, so an unconfirmed model reads as `unknown` instead of being reported as fact. Several CLIs never report a model, so `unknown` is the expected value for many tasks. Cost estimation still falls back to the request, and both fields are stored so a reader can tell which basis a row used.
- Human surfaces show the pair: `gpt-5.6` when request and observation agree, `gpt-5.6?` when a request was never confirmed, and `composer-2 (asked auto)` when the CLI served something other than what was asked for.
- Fixed: grok runs that stopped early were recorded as successes. grok reports a cut-short run in the same envelope shape as a completed one — no error type, real text, real usage and cost — and only `stopReason` tells them apart. Three stored tasks carry `cancelled`, one of them an audit that stopped mid-sentence after five turns and $0.22.
- Fixed: opencode's insufficient-balance refusal went unrecognised. It arrives as an HTTP 401 body rather than a 429 or 402, so no marker was written, `aid agent quota` kept reporting opencode as OK, and aid kept dispatching to an account that could not pay. Unlike a time-based quota this does not recover on its own, so the cooldown is a day, with `aid config clear-limit opencode` as the escape hatch after topping up.
- Retries, cascades, best-of children and self-heal retries inherit the requested model rather than an incidental observation, so a derived dispatch asks for what was asked before instead of freezing a CLI's default into an explicit request.
- Per-family quota marking continues to read the requested model on purpose: it asks which family aid aimed at, and plain-text CLIs such as agy never echo a model at all.
- Historical task rows are not rewritten. They were written by the collapsing path, so they are requests at best and wrong guesses at worst; back-filling observations from them would launder guesses into evidence.


## v10.0.0 (2026-08-05)
- BREAKING: the `auto` agent is removed. Declare a task profile and use `aid advise` to pick an agent; `aid run auto` and batch `agent = "auto"` now fail with that hint.
- BREAKING: agent success rates recorded before this release are inflated. Streaming agents took their final status from the exit code alone, so a CLI that exited 0 while reporting an API, auth, or quota error was stored as done. Historical rows are not rewritten — treat pre-v10 success rates as an upper bound.
- Tasks now carry a declared profile: `--difficulty`, `--budget`, `--urgency`, `--rigor`, persisted on the task and accepted by `aid run`, `aid advise`, and batch TOML.
- New `aid advise "<prompt>"` prints the agent aid would choose, with a per-term score breakdown, cost and duration estimates, and the reason every other candidate fell short. It dispatches nothing and writes nothing.
- New `aid agent list --json` and `aid agent show <name> --json` expose the fleet inventory: install state, quota and reset time, per-category history, available models, and current load.
- New MCP tools `aid_agents` and `aid_advise`, and `aid hook session-start` reports agent quota state when any agent is limited.
- New built-in agent `grok`, wired from captured CLI behaviour: it reports its real model, tokens and cost, which most adapters do not.
- Dispatched agents can now delegate: a descendant task may re-enter an ancestor's worktree lease, `AID_TASK_ID` links sub-tasks into the task tree, nesting is capped at depth 2, and a child may not exceed its parent's declared budget or difficulty.
- Quota exhaustion is recognised per provider from captured wording — codex, droid, qwen, agy and oz each phrase it differently, and none matched the previous generic phrase list. Reset times parse four real formats instead of defaulting to "~1h".
- agy meters model families separately: an exhausted gemini allowance no longer takes its working claude allowance out of rotation, and dispatch switches to a healthy family.
- The idle watchdog no longer counts aid's own nudges as agent activity, so a stalled task is detected instead of running to its hard timeout.
- Auto-cascade is category-aware and skips unhealthy routes, including a gemini account that no longer serves individual tiers.
- Advice eligibility is a ranking penalty rather than a hard gate, so a caller always sees usable alternatives with the reason each fell short.
- `aid build` falls back to a writable target directory when the configured one is not, so agents under a sandbox can verify their own work.
- The model catalog is refreshed from live CLI output: current defaults such as codex's gpt-5.6-sol are present, oz gains a profile row, and a task whose model is unknown reports unknown cost instead of $0.00.
- qwen works again: it no longer receives flags its CLI does not accept, its model comes from the configured plan rather than a byte-order accident, and session resume is supported.
- The cursor adapter identifies its binary by asking it: another vendor installing a binary named `agent` was silently hijacking every cursor dispatch. Its default model is composer-2.5; composer-2 has been delisted.


## v9.12.2 (2026-08-05)
- Show which files an oz task touched: `tool_call` events carried only the tool name, so every `edit_files` call rendered as the bare string `edit_files` in `aid board`, `aid show --events` and the TUI while the event's own `file_paths` and `title` were discarded
- Build oz tool details from the title plus every touched path, attach the paths as `files` metadata, and classify `edit_files` as a file write
- Preserve file activity in task fallbacks: `aid export --sharegpt` fallback and a failed task's salvaged `partial-work.md` matched tool calls only, so a task that just edited or just read files reported that nothing had been recorded — both now cover file reads and file writes for every agent
- Split oz's inline tests into a sibling `oz_tests.rs` to stay under the 300-line file limit


## v9.12.1 (2026-08-04)
- Stop killing healthy Cursor tasks as "stuck in a loop"
- Fix Cursor event parsing picking the wrong key: `tool_call` objects now carry sibling metadata (`hookAdditionalContexts`, `startedAtMs`, `completedAtMs`, `toolCallId`), and taking the alphabetically first key collapsed every read/shell/write call into one identical event string, lost FileWrite/FileRead classification, and rendered every completed call as `completed: completedAtMs`
- Select the real tool entry by its `ToolCall` suffix, map write/edit/delete to FileWrite and read to FileRead, and keep unknown tools distinct by including the tool name and arguments in the key
- Remove repetition-counting loop detection entirely: it killed healthy tasks (8 identical events within 2 seconds was enough) while any non-pure pattern evaded it — a plain 8A/8B alternating loop survived 30 simulated minutes. Idle, hung-task, cost and maximum-duration safeguards are unchanged and remain the protection
- Correct the official guide on foreground idle and `--timeout`: idle detection waits on raw output lines, so unparseable output resets it despite no parsed activity, and `--timeout` is activity-aware rather than a hard wall-clock cap


## v9.12.0 (2026-08-04)
- Stop failing codex tasks that already delivered their report: the delivery guard counted codex's closing `todo_list` update as a work event, so a run whose report was written was still marked `missing_final_delivery` and its verdict discarded
- Stop erasing reports that contain a `[MILESTONE]` line: the log writer skipped any line containing that tag anywhere, and aid's own prompt asks agents to emit it, so a report opening with a milestone line never reached the task log
- Dispatch read-only audits as report tasks instead of implementation tasks: prompts phrased `read-only ... audit` are detected from the prompt alone, and such tasks no longer receive the implementer methodology or the git staging guard telling an auditor its deliverable is a commit
- Keep write-capable tasks fully scaffolded: scaffolding suppression requires explicit no-write intent, is clause-scoped around negated verbs (`do not modify` reads as an audit, `then fix the bug` does not), and is kept deliberately separate from dirty-worktree enforcement


## v9.11.0 (2026-07-31)
- Fix agy runs delivering tool narration instead of a report: aid no longer presents a result.md salvaged from the agent log as if it were the requested report, and records a missing-delivery assessment plus an `aid show` banner when the capture is pre-tool narration
- Fix agy `--add-dir` receiving relative paths, which agy rejects outright ("must be an absolute path") while keeping the unresolved entry in its workspace list; the command's working directory now resolves the same way, so sandbox and container mounts agree with the workspace paths
- Fix `aid run agy --model <name>` aborting immediately: agy has no `-m` short alias, so the long `--model` flag is now used
- Fix agy `--read-only` silently degrading to a prompt hint by probing for a plan-mode flag no agy version defines; `--mode plan` (agy 1.1.x) and `--approval-mode plan` (older) are now both detected, and flag probing requires the flag to open a help line rather than appear anywhere in it
- Tell agents that a `[MILESTONE]` line is progress, never a deliverable, and that a turn must not end on one


## v9.10.0 (2026-07-27)
- Ship the comprehensive, release-matched AID operating guide as the built-in `aid-guide` skill
- Refresh the official guide through `aid init`, `aid setup`, and `aid upgrade` while preserving user-owned skills
- Enforce guide maintenance with public-command coverage and installation lifecycle tests


## v9.9.0 (2026-07-27)
- Task artifacts now remain in custody after completion, failure, merge, doctor, clean, and stale-worktree recovery; implicit auto-GC and direct worktree deletion commands are removed.
- New `aid accept`, `aid reject`, and `aid gc --task` commands separate principal acceptance from execution status and make acceptance records append-only.
- Custody GC requires a clean, unchanged artifact manifest and recursively proves every superproject and submodule commit has both an object and a durable ref outside worktree-private Git storage.
- The #866 submodule-loss topology is covered by regression tests: a commit present only under a linked worktree's private `modules/` object store blocks deletion and preserves the worktree.
- Release hygiene no longer runs `git worktree prune` or recommends bulk branch deletion.


## v9.8.0 (2026-07-27)
- Codex tasks no longer report success merely because the CLI exits with code 0. AID now requires a substantive final message after the last tool or todo event, so investigations that consume their turn before writing the report are recorded as missing final deliveries instead of Done.
- Read-only Codex tasks with a missing final delivery automatically resume the captured Codex session once with a focused instruction to write the report from existing evidence. A repeated hollow turn fails cleanly without starting a third attempt.
- Completion summaries no longer promote an early progress update into the task conclusion when final delivery validation failed.
- End-to-end coverage exercises both successful same-session recovery and the repeated-hollow stop condition through a fake Codex CLI and the real task database.


## v9.7.0 (2026-07-26)
- A task that committed to its worktree branch can be continued again. Auto-GC prunes a finished task's worktree directory, after which both `aid run --worktree <branch>` and `aid retry` refused with "Branch <b> has N unmerged commit(s) not on main; refusing to force-reset (would orphan them)". The guard was right that a force-reset would orphan the commits and wrong that a missing directory implies a reset: the branch is intact and only needs its worktree recreated at the tip. This blocked the ordinary review-then-retry loop, and the remedy suggested in the error text read as if it would discard the work.
- `aid run --timeout` now states its unit. The flag had no value name and no help text while being interpreted as seconds, so `--timeout 120` intending minutes silently capped a task at two minutes and killed it with nothing produced.
- `aid show` no longer attributes the base commit's diff to a task that produced nothing. It fell back to `git diff --stat HEAD~1` when earlier ranges came up empty, so a task whose branch tip equalled its base displayed the base commit's own changes as if the task had made them — exactly the case where you most need the output to be trustworthy.
- End-to-end tests no longer inherit the developer's repository config. aid discovers project config from the working directory, so tests running at the repo root had every task they dispatched inherit ai-dispatch's own verify command; with verify set to `cargo test --bin aid` each dispatched task ran the full unit suite as its verification. Beyond removing the flakiness this makes the tests assert against a controlled environment, and it cuts the integration suite from roughly three minutes to about thirty-five seconds.
- This repository's own verify command is now `cargo test --bin aid` rather than `cargo check`, which did not build test targets at all.


## v9.6.0 (2026-07-26)
- Auto-retries no longer escape their worktree into the main repository. `retry_logic.rs` cleared the retry's worktree unconditionally but only set its directory when the worktree still existed, and auto-GC routinely prunes a failed task's worktree before its retry fires — so both were empty and the retry ran in the repo root. On 2026-07-25 that let an auto-retry commit an unreviewed reimplementation straight to `main`; twelve of that day's twenty retries lost a worktree their parent had, across several projects.
- The worktree isolation invariant is now stated once and enforced on the dispatch path instead of being re-derived in a conditional. `ensure_worktree_task_not_repo_root` refuses to launch a task carrying a `worktree_branch` into the repository root, and fails closed when the launch directory or repo anchor cannot be resolved rather than waving the task through. This defect had been patched eight times since June, each time by adjusting the same conditional.
- A retry whose worktree was pruned now recreates it at the branch tip, with `base_branch` set to the branch itself, so the parent attempt's commits survive and the existing force-reset refusal is not tripped.
- A failed verify now fails its task. Previously a task could record `verify_status = failed` while still reporting `status = done` with exit code 0, so anything trusting the status line or exit code — a reviewer, `aid board`, a script, a batch `depends_on` — proceeded on a lie.
- A configured verify that does not run is recorded as a failure with a reason instead of collapsing into `skipped`. A task ending through the dirty-rescue path used to report `skipped` and read as success. Genuine skips — no verify configured, no project file — still pass with exit code 0.
- The retry contract is now explicit: the attempt that failed verify keeps a `failed` record, while an `aid run --retry N` whose retry succeeds still exits 0, so `--retry` remains usable in scripts.
- The verify failure hint is gated on output that actually indicates missing dependencies. It previously suggested installing Node dependencies when a Rust project failed to compile.
- This repository's own verify command is now `cargo test --bin aid` rather than `cargo check`, which did not even build test targets. Every one of the eight prior fixes to the retry defect passed the old gate with a red suite.


## v9.5.0 (2026-07-25)
- New `aid build [check|test|clippy]` runs cargo for a dispatched agent and returns a compact digest instead of raw cargo output: a cold `cargo check --all-targets` with two errors drops from 140 lines / 4496 bytes to 3 lines / 185 bytes. Build progress goes to the task event stream (visible in `aid watch`, the TUI, and `aid board`) rather than into the agent's context, rate-limited to 3 messages with a configurable threshold and interval.
- `aid build` progress reports a compiled-unit count taken from cargo's `compiler-artifact` records, so a slow build is distinguishable from a wedged one. Repeated diagnostics are deduplicated but keep their multiplicity as an `(xN)` suffix; status-line error and warning counts remain unique-diagnostic counts.
- The Rust build cache is now shared across aid worktrees. A new branch's target directory is seeded from a shared `_base` with an APFS clone, bringing `cargo check --all-targets` from 37.13s cold to 8.45s; cloning 1.8 GB takes about 1 second and consumes 8 MB of real disk instead of 1833 MB.
- Clone availability is probed with `clonefile(2)` before seeding, so `cp -c` can no longer silently degrade to a full byte copy on non-APFS or cross-filesystem setups. Seeding records a `seeded` or `skipped` setup event with its reason and elapsed time.
- Branch target directories are seeded from pre-existing `debug/`, `release/`, and `.rustc_info.json` when `_base` does not exist yet, so the cache activates on machines that already have warm artifacts instead of waiting for a non-worktree build that may never happen.
- Branch target directories are now reclaimed when their worktree is removed or pruned and by `aid clean`, preserving `_base` and any branch with a live worktree. Previously nothing ever deleted them.
- Branch target directories stay namespaced inside the project's target root, so two projects using the same branch name no longer collide, and a branch can no longer be created beside unrelated projects' caches.
- `CARGO_TARGET_DIR` injection is centralized in one helper covering dispatch, background runs, verify, merge-verify, and container runs. Dispatched prompts for Rust projects state that a warm shared target directory is already configured and must not be overridden.
- `RUSTC_WRAPPER=sccache` was evaluated and rejected: the measured Rust cache hit rate across fresh target directories was 0.00% (1 hit / 114 misses, reproduced twice), because rustc invocations embed target-dir-specific absolute paths. The negative result is recorded in `docs/shared-cargo-cache-measurements.md`.


## v9.4.0 (2026-07-25)
- Fix: post-completion auto-retries of background tasks no longer fail instantly with `Failed during worktree setup: Not a git repository` — an explicit `--repo` is now honored instead of being discarded by an eagerly-evaluated `--dir` fallback
- Fix: a completed task's worktree is no longer pruned before aid decides whether to dispatch a verify/checklist/hang/model-selfheal retry, so the retry no longer inherits a directory aid just deleted
- Fix: retries whose worktree is gone now target the task's repository instead of a stale or empty directory, and refuse to dispatch when no usable directory can be determined
- Fix: `aid batch retry` keeps a task's configured subdirectory instead of silently redirecting the retry to the repository root
- Fix: retries preserve worktree path and branch metadata, so isolation is no longer lost across successive retry generations
- Safety: a task worktree can never be the repository's main checkout or the checkout it was dispatched from — `existing_worktree_path` skips the main working tree and `create_worktree` rejects any candidate equal to the repo path on every return path
- Safety: tasks whose stored worktree path equals their repository path are refused by retry, cascade, batch retry and merge, so historical records cannot commit into a main checkout


## v9.3.2 (2026-07-16)
- Fix: `aid run`'s process exit code now reflects the dispatched task's real outcome (0=Done, non-zero=Failed/Stopped/verify-failed) instead of always exiting 0 regardless of task result; `--bg` and `--dry-run` continue to exit 0 immediately as before
- Fix: foreground `aid run` completion now always prints one unambiguous, tagged status line (`[STATUS=DONE]`/`[STATUS=FAILED]`/`[STATUS=VERIFY_FAILED]`/`[STATUS=BG_RUNNING]`) so it can no longer be confused with a background-dispatch message, including when the task's own `--verify` step fails but the task status is kept as Done
- Fix: retry/cascade chains now propagate the correct final task ID back to the top-level `aid run` caller instead of the stale original task ID


## v9.3.1 (2026-07-16)
- Fix: `aid stop`/`aid kill` now release the task's `.aid-lock` on termination (including a race found in cross-audit where a still-Pending task's lock was skipped), so redispatching to the same worktree no longer permanently fails with "Worktree ... is locked" after a stopped or dead task (fixes #166)
- Fix: worktree reuse now uses a liveness-only lock preflight (`ensure_live_worktree_unlocked`) instead of a store-less check that could never recognize a stopped task's lock as stale, while still correctly rejecting reuse when a concurrent task's lock PID is genuinely alive
- Fix: `preserve_worktree`'s auto-commit failure is no longer swallowed silently — it now emits a warning
- Fix: `aid unstick` (default nudge mode) now checks worker/agent process liveness before sending a nudge and fails fast with a pointer to `--escalate`/`aid stop` instead of reporting false success against a dead worker (fixes #167)


## v9.3.0 (2026-07-09)
- Track each task's FINAL worktree HEAD/branch (agents that `git switch -c` to a new branch are now recorded correctly)
- `aid show` reports what was delivered: diff-stat + final commit subject + real final branch, with a prominent warning when the agent switched away from the dispatch branch
- `aid merge` now targets the agent's real final branch instead of the dispatch-time branch, preventing silent merges of the wrong (empty/stale) branch; drift requires `--force`
- Capture final state before worktree cleanup on all completion exits (done / fail / stop), so failed and stopped tasks also record their real branch
- schema: add nullable `final_head_sha` / `final_branch` columns (idempotent migration)


## v9.2.0 (2026-07-08)
- fix(reaper): terminalize awaiting_input/stalled tasks with dead workers — failure writes were SQL no-ops for those states, leaving tasks non-terminal forever; named status sets (ACTIVE_TASK_STATUSES / ACTIVE_EXECUTION_FAILURE_STATUSES) now shared by store and lifecycle
- fix(reaper): kill worker+agent processes unconditionally once a reap condition holds — kills were gated on the DB row transition, leaking processes when a concurrent path had already terminalized the task; aid stop now also kills Stalled tasks' processes
- fix(worktree): lease-based .aid-lock {task_id, owner_pid, worker_pid} — background workers re-key the lock to their own PID so it survives launcher exit; clears require matching task_id; lock checks are side-effect-free; stale-lock recovery re-validates captured content and restores a concurrently acquired fresh lock instead of clobbering it
- fix(lifecycle): route foreground max-duration timeouts and background worker errors through post_run_lifecycle — on_fail hooks, failed-worktree cleanup, retry/cascade, hung recovery and webhooks now fire on those paths; exactly-once completions.jsonl append
- refactor(store): split task_queries into metrics/similarity/worktree query modules (300-line rule compliance)


## v9.1.1 (2026-07-06)
- fix(tui): default `aid watch --tui` scope now shows active tasks from previous days as well as today's tasks, so a task that started yesterday but is still Running/AwaitingInput/Stalled/Waiting/Pending stays visible after midnight
- fix(output): stdout/transcript-only agents such as agy now autosave plain Markdown transcripts to task output and count transcript/log fallback content in hollow-output detection, avoiding false `hollow_output` assessments when the agent produced a substantive deliverable


## v9.1.0 (2026-07-04)
- feat(hang): first-token dead-stream detection — reap a streaming agent that emits no raw PTY output within 180s (env AID_FIRST_TOKEN_TIMEOUT_SECS) while still at zero real progress, instead of waiting the full idle timeout; gated to streaming agents and reset on any raw byte so live tasks are never falsely reaped
- feat(hang): transient auto-recovery — a first-token dead-stream hang auto-retries once with a fresh session (and first cascade agent, if configured) even without --retry, loop-capped via the retry-chain marker; ordinary idle hangs keep their existing gating
- fix(budget): parse daily/weekly/monthly (and day/week/month) budget windows — previously only Nh/Nd/Nm suffixes were understood, so a "daily" window silently fell back to counting all tasks ever (a lifetime cap masquerading as daily); also warn when a non-empty window is unrecognized
- fix(idle): skip the idle auto-nudge for non-interactive exec agents (codex) that never read stdin — such agents now go straight to escalate instead of emitting a useless nudge; new Agent::accepts_idle_nudge() capability
- fix(cost): price codex gpt-5.5 at the premium tier ($2.5/$15) instead of the generic gpt-5 rate
- fix(cost): correct the stale gpt-5.4 catalog price ($2/$12 standard -> $2.5/$15 premium) and stop mis-pricing gpt-5.4-mini as the flagship (it matched the "gpt-5.4" substring and was billed ~6x; now correctly $0.4/$1.6)


## v9.0.0 (2026-07-03)
- Architecture-audit release: 25 issues (#139-#151, #153-#164) from the 2026-07 three-lens architecture audit fixed and cross-audited; see docs/audit-architecture-2026-07.md for the full map
- feat(lifecycle): task status transitions are now guarded by a legal-transition graph with intent-named methods (task_lifecycle); failure salvage moved out of store mutations; background/batch tasks run the full post-run lifecycle (checklist retry, hooks, peer review, audits) via LifecycleMode
- feat(timeouts): one TimeoutPolicy resolved at dispatch replaces 14 scattered mechanisms; foreground max-duration is activity-aware (streams past the cap are no longer killed); idle detection counts any parsed event as liveness; hidden 300s fallback removed
- fix(pty): PTY pipeline no longer loses workgroup findings, re-saves session ids, or corrupts split multi-byte UTF-8; PTY logs strip escapes; both pipelines kill with TERM-grace-KILL; three PTY end-to-end tests added
- fix(retry): effective dispatch args persisted on the task and rehydrated by all retry paths — retries no longer silently drop team/context/scope/skills/worktree; cascade inherits the original worktree
- fix(budget): name-only budgets aggregate real usage scoped to their project and only gate that project's dispatches; token limits enforced
- fix(agents): agy read-only falls back to prompt-prefix instead of hard-failing; kilo/mimo rate limits no longer bench OpenCode; kilo/mimo declare needs_pty (piped stdout is swallowed, empirically verified); adapter layer collapsed via shared read-only helper, parse_completion default, and overlay delegate specs for kilo/mimo/qwen (net -170 LOC)
- feat(cli): real `aid wait` subcommand and watch --wait; --timeout/--exit-on-await honored; show --full/--events implemented with mutually-exclusive mode flags; event details keep full text in metadata past the 80-char cap; `completions` renamed to `notifications`; unknown [project] keys rejected
- refactor(layering): model catalog, worktree removal, hung recovery, task actions/views extracted from cmd/ — no lower layer imports CLI command modules; dispatch handlers grouped by verb domain; dead surface swept (~120 LOC) and ~/.aid/shared cleanup wired into aid clean
- fix(release): scripts/release.sh --dry-run is side-effect free; dispatch aborts cleanly when the status guard rejects a transition; malformed-lock cleanup TOCTOU closed


## v8.105.0 (2026-07-03)
- feat(agent): agents can now be disabled via `disabled = true` in agent_config.toml, managed by `aid agent config <name> --disable/--enable`; disabled agents are hidden from `aid config agents` (with a one-line summary), skipped by auto-selection, fallback chains, and team preferences, and explicit dispatch fails fast with an enable hint; `aid ask`/`aid explain` bail clearly when their default agent is disabled
- fix(watcher): strip OSC (BEL/ST-terminated) and CSI terminal escape sequences at the stream choke point before event parsing — droid >=0.159 prefixes window-title/progress escapes to its stream-json lines under a PTY, which made every droid task since 2026-06-29 fail or be killed as hung; root cause documented in docs/investigation-droid-osc-escapes.md
- feat(salvage): failed tasks with a worktree now deterministically write task_dir/partial-work.md (git status summary, diff stat incl. untracked, last activity before failure) and best-effort WIP-commit uncommitted changes on the task branch (hooks and signing disabled so the failure path never blocks)
- feat(show): `aid show` reports a live Worktree State section; untracked/staged-only partial work no longer renders as "(no changes detected)"
- fix(worktree): `aid worktree prune` skips worktrees with uncommitted changes instead of force-removing them


## v8.104.0 (2026-07-03)
- fix(audit): stdout-only agents (agy/gemini) and read-only audits no longer produce empty results — persist_result_file() now falls back to extracting the agent's final output from the event log into task_dir/result.md when the agent emitted its report to stdout instead of writing the file
- fix(export): aid export / .md export now reads the persisted task_dir/result.md when output_path is unset, so audit reports from stdout-only agents surface in exports too
- feat(retry): add --bg flag to aid retry for non-blocking dispatch, matching aid run --bg (previously retry always blocked in the foreground)
- feat(watchdog): raise the default idle timeout from 300s to 600s so agents are not falsely reaped during long silent phases like a cold cargo build (per-agent/per-task overrides still apply)


## v8.103.0 (2026-06-29)
- fix(tui): TUI now shows all task types — newly-dispatched Waiting/Pending tasks (and Skipped/Stopped) are no longer hidden in the multipane view; previously the status filter only kept Running/AwaitingInput/Stalled/Done/Merged/Failed, so a freshly-dispatched task stayed invisible until it started running
- feat(tui): add a Created timestamp column to the board table and a "Created {time}" line to each multipane pane (local time, %m-%d %H:%M)


## v8.102.0 (2026-06-29)
- feat(model): auto-heal when an agent fails because its selected model id is unavailable (deprecated/renamed/unsupported — e.g. opencode "Model not found", codex "model not supported", mimo 400). aid now detects this class of failure and automatically retries once forcing the agent's own current default model, so a stale model selection no longer hard-fails the task.
- feat(model): new `force_default_model` dispatch path bypasses smart-routing, budget, and configured defaults so the self-heal retry always lands on a guaranteed-valid model. Loop-guarded to run at most once per retry chain.
- fix(model): refresh stale built-in model tables — codex now uses gpt-5.5 / gpt-5.4 / gpt-5.4-mini (the old gpt-4.1 lineup was rejected by the API); opencode now uses provider-prefixed current ids (opencode/glm-5.2, opencode/kimi-k2.6, opencode/deepseek-v4-flash-free, opencode/nemotron-3-ultra-free, opencode/mimo-v2.5-free — the old bare glm-4.7 etc. were "model not found").
- fix(selection): budget mode now prefers free models — a paid model must be clearly stronger to win, so trivial budget-mode tasks route to free agents (kilo / qwen / free opencode) instead of a marginally better paid model.


## v8.101.1 (2026-06-29)
- fix(retry): resume agent sessions across the whole opencode family (opencode, kilo, mimocode) plus droid, not just opencode. Retry/iterate/post-done/verify/dirty-rescue now propagate the stored `agent_session_id` for every agent that can replay it via `--session`/`--continue`/`--fork` (or droid's `-s`), via a new `AgentKind::supports_session_resume()` capability.


## v8.101.0 (2026-06-29)
- feat(agent): add `mimocode` agent wrapping Xiaomi MiMo Code CLI (opencode-family fork). Dispatch via `aid run mimocode "<prompt>"`. Reuses the opencode JSON event parser like `kilo`; supports `--dir`, sessions, context files, and budget (`--variant minimal`).
- fix(mimocode): always pass an explicit `-m`, defaulting to `mimo/mimo-auto`. MiMo's own CLI default (`mimo-v2.5-pro-ultraspeed`) is server-rejected (HTTP 400), which had made every non-routed/complex dispatch fail immediately.
- fix(cost): scope MiMo zero-cost pricing to the native `mimo/` provider so paid models containing "mimo" (e.g. `opencode/mimo-v2-flash`) are no longer wrongly zero-costed.


## v8.100.13 (2026-06-29)
- fix(board): `aid board --json` is no longer suppressed by the anti-poll throttle. The cooldown/repeat/rate-limit guard ran before JSON was emitted and could exit early with a human-readable "[aid] Board checked Ns ago" hint or a non-zero status, so a script polling `--json` intermittently got empty output, non-JSON text, or exit(1). JSON mode now bypasses the throttle entirely and always prints a valid JSON array; the human (non-json) path keeps its unchanged anti-poll behavior.


## v8.100.12 (2026-06-29)
- fix(dispatch): idle watchdog now tracks real task progress (milestones/tool-calls) instead of raw PTY bytes — spinner/"thinking" chatter no longer masks a hung agent. Previously only Codex plain-text was safe; now correct across all PTY streaming agents (opencode/cursor/kilo/custom) whose status lines were classified as reasoning and reset the idle clock.
- fix(dispatch): zombie reaper backstop for a live worker whose monitor is wedged — a running task with no progress event beyond 2x its idle timeout is now reaped and its orphaned agent killed. AwaitingInput/Stalled tasks (legitimately waiting on a human) are never killed.
- fix(dispatch): terminal completion sentinel "=== AID TASK <id> DONE|FAILED ===" is emitted on every terminal path including wedged-worker kills, giving scripts a reliable done-signal instead of guessing from output.md growth or result.md presence.
- fix(show): aid show and board now print an explicit "Status: DONE/FAILED" for a terminal task that has no result file, so a finished task no longer reads as still-running.
- fix(run): interrupted foreground aid run/retry now converge — the task is recorded Failed (not left "running" for 24h) and the agent child is killed instead of being collateral-killed by PTY hangup with no status update. Foreground tasks now write a run spec so the orphan reaper catches them, and a completion can no longer overwrite an interrupt-set Failed status.


## v8.100.11 (2026-06-24)
- fix(dispatch): agents that commit all their work are no longer falsely warned "made no code changes in worktree". read_empty_diff only inspected uncommitted (git diff HEAD) and staged (git diff --cached) state, so a clean worktree with commits ahead of base evaluated as empty — the better-behaved the agent (commits everything, leaves a clean tree), the more reliably it was misreported. The check now also runs a three-dot base...HEAD committed-vs-fork diff, threading the task base branch through maybe_flag_empty_worktree_diff and the same-bugged maybe_flag_hollow_output, with a default-branch fallback (origin/HEAD then main then master) that degrades to the prior dirty-only behavior when no base resolves. Cross-audited SHIP; 4 new adversarial regression tests.
- fix(test): stop batch_refills_pending_tasks_when_slots_free_up from flaking under release-time load — the ~0.4s-ideal test asserted a 3s wall-clock bound that 8 binary spawns intermittently exceeded under parallel compile/test load (~66% pass rate); raised to a load-tolerant 15s ceiling that still catches a stalled refill.


## v8.100.10 (2026-06-24)
- fix(dispatch): orphaned background tasks now fail-fast on idle timeout instead of hanging "running" forever (a codex task sat idle 32 min until a manual stop). Background agents run under a detached PTY worker whose idle watchdog only polls while that worker is alive; if the worker exited or was killed while the agent child stayed orphaned, nothing converted "running but silent" into a hung failure. `check_zombie_tasks` now runs an independent orphan reaper that fails a task only when BOTH its supervising worker PID is dead/absent AND its latest event predates the task's dispatched idle timeout, then kills the orphaned agent child and records a hung-detected event.


## v8.100.9 (2026-06-07)
- fix(worktree): reusing a `--worktree` branch name no longer orphans the prior task's unmerged commit (#137). The fallback "existing branch" path in `create_worktree` ran `git branch -f <branch> HEAD` unconditionally when the worktree dir was pruned but the branch ref remained — silently orphaning unmerged commits (reachable only via reflog). The lifecycle made this routine: on completion aid prunes the worktree dir but keeps the branch, so same-name reuse always missed the safe `reconcile` path and hit the unguarded force-reset.
- New `reconcile::ensure_branch_force_reset_is_safe` resolves the base ref to a concrete OID once, refuses the force-reset with a clear `aid worktree remove` hint when `<base>..<branch>` has unmerged commits, and returns that OID so the same commit object is used for both the safety check and `git branch -f` — closing a TOCTOU window where symbolic `HEAD` could resolve differently between check and reset (found in cross-audit).


## v8.100.8 (2026-06-05)
- fix(sandbox): mount linked-worktree git directories in container `--sandbox` mode (#127). When `cwd` is a linked git worktree, `wrap_command` now bind-mounts the worktree's commondir (and the per-worktree gitdir only when it lives outside commondir) so `git add`/`git commit` inside the Apple-container sandbox can reach the shared object database — the symmetric fix to #126's codex-sandbox case.
- refactor: extract `resolve_worktree_gitdir`/`read_commondir` into a shared `src/worktree_layout.rs` used by both the codex adapter and the container sandbox; mounts are computed non-overlapping to avoid nested bind mounts.


## v8.100.7 (2026-06-05)
- fix(dispatch): task ID collisions (#134) — a 5-layer fix. `TaskId`/`WorkgroupId` widened from 16-bit (`t-{u16:04x}`, 65 536 values) to u32 hex (`t-`/`wg-{:08x}`), drastically cutting birthday-paradox collision odds.
- fix(dispatch): generated task IDs now insert-and-retry on a UNIQUE/PRIMARY KEY conflict (bounded loop, rusqlite extended code 1555) instead of erroring — previously regenerate-retry only ran for explicit `--task-id`.
- fix(dispatch): data-loss fix — the task row is now committed (claiming the ID) BEFORE any worktree/branch mutation, so a failed dispatch can no longer force-reset the target branch to base HEAD and orphan the prior commit.
- fix(dispatch): symmetric failure handling — every post-insert error path marks the task Failed atomically, and the worktree lock is released on all error paths via an RAII guard.
- fix(board): widen ID / Parent / Group columns to keep rows aligned with the new 8-hex IDs.


## v8.100.6 (2026-06-04)
- fix(dispatch): hollow-output guard now counts characters, not bytes (#131) — a 199-char/205-byte agent preamble was slipping past the 200-byte threshold, so zero-delivery audit tasks were silently marked Done with no HollowOutput flag. `output_content_length` now uses `chars().count()` in both branches.
- fix(dispatch): broaden audit-report detection to auditor-role prompts (#132) — an adversarial read-only audit prompt dispatched without `--read-only`/`--result-file` failed to engage the `## Findings` report flow. Added `strong_audit_intent` (auditor-role declaration or "audit ... against <baseline>") as a trigger; `skips_dirty_enforcement` stays strict and decoupled.
- test(gemini): serialize env-mutating trust-workspace tests (#133) — two tests mutating the process-global `GEMINI_CLI_TRUST_WORKSPACE` raced under parallel `cargo test`, intermittently failing `release.sh`. Now serialized via a shared mutex matching the existing `sandbox.rs`/`state_tests.rs` pattern.


## v8.100.5 (2026-06-02)
- fix(routing): guard `audit`/`review`/`verify` prompts from silent cheap-model downgrade. `is_simple_for_routing()` only denylisted `"security audit"`, so short audit/review/verify prompts slipped through as "simple" and got routed to the cheapest (nano) model — the wrong model for correctness-critical work. The denylist now uses substring `"audit"` (covers cross-audit/security-audit) plus `"review"` and `"verify"`; such prompts now defer to the agent's own configured model. No model version is pinned.


## v8.100.4 (2026-06-01)
- fix(dispatch): correct dirty-worktree baseline subtraction in `final_dirty_assertion` — it now subtracts the pre-task dirty baseline (matching `rescue`), so a user's pre-existing uncommitted files in a shared `--dir .` no longer flip a completed audit/report task from Done to Failed after its report was already written. Baseline-path parsing promoted to a shared `src/worktree/baseline.rs` helper used by both rescue and the final assertion.
- fix(dispatch): audit report-mode tasks skip dirty-worktree enforcement entirely (rescue + assertion), driven by a narrow `skips_dirty_enforcement` predicate. The skip is decoupled from result.md auto-set so a non-read-only write-intent task (e.g. "review and fix X" with --result-file) keeps its uncommitted-changes safety net.
- fix(dispatch): recompute and persist `log_path` when an explicit task ID collides and is auto-suffixed (t-ebcf -> t-ebcf-2); the worker previously wrote events to the original ID's log file.
- fix(dispatch): re-key the worktree `.aid-lock` owner to the suffixed task ID after an AutoSuffix collision, so lock ownership diagnostics are no longer stale under --worktree.


## v8.100.3 (2026-05-28)
- fix(agent/codex): include common gitdir in sandbox writable_roots — linked git worktrees share `.git/objects/` with the main repo, but the codex sandbox previously only had the per-worktree gitdir (`.git/worktrees/<name>/`) in `writable_roots`. Writes to the shared object database were blocked, codex's per-task gitdir-rewrite workaround didn't persist past sandbox teardown, and entire commits were silently lost on the worktree's branch — the SEV-1 class documented in #126 (290 LoC + 8 tests of iter-E2a wiped, no reflog trace, no fsck recovery). Fix: also include the common gitdir, resolved via the standard `<gitdir>/commondir` file. Falls back to current single-entry behavior if commondir is missing. Cross-audited by codex (t-fa15: SHIP) and gemini (t-4d12: noted container `--sandbox` mode needs symmetric fix in `src/sandbox.rs::wrap_command`, tracked as follow-up — that path triggers only when user explicitly passes `--sandbox` and is unrelated to the iter-E2a loss).


## v8.100.2 (2026-05-23)
- fix(log): clarify worktree-cleanup messages across 6 sites. The old `[aid] Removed completed worktree {path}` (and its peers) read like aid destroyed the agent's work, when in reality those cleanups only run after commits are safely on the branch (or only on empty branches that fast-failed in <10s). New wording leads with the safety guarantee (or honestly states what's discarded) and adds a restore hint where applicable. Affected logs: `cleanup_completed_worktree`, `maybe_cleanup_fast_fail_impl`, `remove_worktree` (git + fallback path), `aid worktree prune`, `aid clean --worktrees`, and `aid retry --reset`. Cross-audited by codex (t-9808).


## v8.100.1 (2026-05-20)
- fix(agent/antigravity): probe `agy --help` once per process (cached via `OnceLock`) so the adapter auto-unlocks `--approval-mode`, `-m`, and `stream-json` when upstream agy ships them — no aid redeploy required.
- fix(agent/antigravity): tiered `read_only` fallback — when agy lacks plan mode but `--sandbox` is on and the container CLI is available, aid lets the container enforce read-only at the OS layer instead of hard-bailing. Without sandbox, the error now names both `--sandbox` and `gemini` as concrete next steps.
- fix(agent/antigravity): `parse_completion` now attributes `gemini-3-pro-preview` and `$0.00` (Google One free tier) so `aid stats` and usage rollups are no longer blind to agy runs.
- feat(run): expose `RunOpts.sandbox` so adapters can branch on container availability (threaded through CLI, batch, background, and all `RunOpts` construction sites).


## v8.100.0 (2026-05-20)
- feat(agent): add Antigravity CLI (`agy`) as a first-class agent — Google is migrating Gemini CLI users on Google One / Gemini Code Assist (individuals) to the new `agy` binary; the legacy `gemini` CLI stops serving those tiers on June 18, 2026. The new adapter is non-streaming (plain text, no model flag, no plan mode) with a long `--print-timeout 24h` so aid keeps managing task timeouts. `agy` is wired through detection, binary preflight, adapter dispatch, setup wizard, usage rollups, `aid config agents`, selection scoring, auto-skills (researcher), TUI color, and the `AgentKind::Antigravity` enum. Paying API users keep using `gemini`; both adapters coexist.
- fix(agent/antigravity): bail with a clear error when `--read-only` is requested against `agy` (1.0 has no plan mode and would otherwise hang on an unanswerable permission prompt), warn when `--model` is supplied (silently ignored by `agy` 1.0), and make agy's own `--print-timeout` long enough that aid's task timeout always fires first.
- fix(tui): change Antigravity color from `LightGreen` to `LightYellow` — was previously colliding with Copilot in chart series.
- chore: gitignore `.antigravitycli/` session marker that `agy` writes into the workspace root.


## v8.99.11 (2026-05-20)
- fix(report-mode): narrow audit-keyword auto-detect to gated, word-boundary matching — prompts like "Add an audit log feature", "Redesign the audit subsystem", or "Implement the requested fix" no longer wrongly trigger audit-report mode, which used to silently inject `<aid-result-file>` plus a "produce a Markdown audit report starting with `## Findings`" instruction into the prompt. Detection now requires `read_only=true` OR an explicit `--result-file` AND a word-boundary match on AUDIT_TERMS (was: any `.contains()` substring on a lowercased prompt). AUDIT_NOUN_PHRASES (`audit log`, `audit trail`, `add an audit`, `add audit`) are stripped before audit-term matching, so legitimate audits that mention an audit-log feature ("cross-audit the audit log feature") still trigger correctly. New regression tests cover uppercase / leading whitespace / punctuation / hyphenated terms / strip-then-match overlap; the bug was discovered when an `aid batch` for an implementation task whose spec said "This is an implementation task, not an audit" was nevertheless mutated into a report-only task and produced zero code changes.
- fix(board): surface delivery_assessment in text `aid board` — terminal tasks with `delivery_assessment=empty_diff` or `hollow_output` now render a `[delivery:empty_diff]` / `[delivery:hollow_output]` suffix in the default text board, not only in `--json` and `aid tree`. A 0-diff task that burned thousands of tokens is no longer indistinguishable from a finished implementation. Includes a refactor of `src/board.rs` 431→296 lines via `src/board/detail.rs` extraction to satisfy the project's 300-line-per-file rule.
- fix(watcher): persist exit_code in foreground streaming success AND loop-kill paths — `watch_streaming` was writing the exit code to the completion event text but not to `tasks.exit_code`. The loop-detector kill path also bypassed the wait+exit-code finalization via early `return Ok(info)` (now `break`), so loop-killed foreground streaming tasks landed with `exit_code: None`. Both paths now correctly persist `info.exit_code` before returning, matching what the background PTY watcher (`src/pty_watch.rs`) already did. New tests cover the normal-success and loop-kill paths.
- docs: ship `docs/aid-improvements-2026-05-20.md` + companion `docs/research/2026-05-20-code-survey-codex.md` — comprehensive v9.0 planning analysis. Surfaces 5 new code-level findings (codex `-s workspace-write` flag never threaded through; cross-agent permission inconsistency where `read_only` means different things to Cursor/Gemini/Codex/OpenCode; audit-report classifier opacity — now partly fixed by the report-mode change above; `delivery_assessment` hidden from the default text board — now fixed; intent-vs-artifact mismatch unobserved), re-triages the 14 open items from `docs/ux-debt.md` against the v8.95–v8.99 CHANGELOG, names 4 recurring v8.95–v8.99 themes (worktree primitive instability, watcher loop-detector key gaps, BYOK permission plumbing, half-built audit-report scaffolding), and proposes a v9.0.0 must-fix list. Full file:line citations in the companion artifact.


## v8.99.10 (2026-05-13)
- fix(worktree): atomic lock acquisition closes a concurrent-dispatch race that let two `aid run --worktree <same-branch>` invocations against the same repo silently share the same physical worktree directory and clobber each other's commits. Real-world incident: parallel codex agents (P1/P2/P3) all wrote to `~/.aid/worktrees/<repo>-<hash>/<branch>` and rebased each other away, losing P2/P3 commits entirely. Root cause had two layers: (1) `create_worktree` returned an existing worktree as `created = false` even when another task was actively writing (designed for resume, not concurrent use); (2) the `.aid-lock` mechanism in `run_dispatch_prepare` was TOCTOU — `check_worktree_lock` then `write_worktree_lock` are two separate syscalls, so two racing dispatches both passed the check and both wrote, second overwriting the first. Fix in `src/worktree/state.rs` replaces the check-then-write with `try_acquire_worktree_lock`: write the full `task=…\npid=…` content to a unique temp path `.aid-lock.tmp.<pid>.<nanos>.<counter>`, then `std::fs::hard_link(temp, .aid-lock)` to atomically commit (fails `AlreadyExists`/`EEXIST` if target exists). Invariant: `.aid-lock` either does not exist or contains a fully-written task/pid pair — no partial state. On `AlreadyExists`: dead-pid locks recover via existing `check_worktree_lock` auto-clear; pre-fix malformed locks (empty/legacy crash residue) are atomically taken via `rename(.aid-lock, .aid-lock.malformed.<unique>)` so only the rename winner removes the file (loser sees `ENOENT` and retries hard_link). Three `create_worktree` reuse paths now call `ensure_worktree_unlocked` before returning an existing worktree, so concurrent callers get a clear `locked by task X — concurrent access prevented. Use separate worktree names for parallel tasks.` error instead of silent sharing. `clear_worktree_lock` now also sweeps orphan `.aid-lock.tmp.*` and `.aid-lock.malformed.*` files left by crashed acquisitions. Regression coverage in `src/worktree/lock_tests.rs`: empty-legacy-lock recovery, multi-threaded malformed-cleanup race asserts exactly one winner + correct holder report on the loser, orphan temp/malformed sweep, and `create_worktree` reuse rejection on a live lock. Three rounds of adversarial cross-audit (codex) closed an initial check-then-write TOCTOU, then a partial-write window between `create_new` and `write_all`, then a malformed-cleanup race where two processes both observed `holder.is_none()` and both called `remove_file`. POSIX `rename(2)` + Rust `std::fs::hard_link` semantics verified against man7/Apple/rustdoc.


## v8.99.9 (2026-05-07)
- fix(byok): align embedded MiMo manifest with vendor spec — `mimo-v2.5-pro` / `mimo-v2.5` now declare `context = 1048576` (1M) and `output = 131072` (128K), up from the stale `131072 / 8192` defaults that were truncating long-output agent tasks at 8192 tokens. The `output` field flows through `scripts/aid-byok-lib.sh` into `opencode.json`'s `limit.output` and is sent as `max_tokens` by `@ai-sdk/openai-compatible`, so the prior value was an active cap, not just metadata. Authoritative numbers cross-verified against OpenRouter model registry, HuggingFace MiMo-V2.5-Pro/V2.5 model cards, and Pi catalog. Manifest also gains two preamble notes documenting the >256K pricing-tier doubling and opencode's `OPENCODE_EXPERIMENTAL_OUTPUT_TOKEN_MAX` (default 32000) — users wanting the full 131072 ceiling must raise that env var.


## v8.99.8 (2026-05-04)
- fix(droid): include tool args in event detail + populate `metadata.command` so `LoopDetector` keys per-target. Previously every droid `tool_call` event was logged with `detail = tool_name` only (e.g. `"Read"`) and no metadata, so 8 consecutive Reads of *different* files all hashed to the same key and false-positive tripped the loop kill — `t-3601` was killed at 6m17s mid-legit-exploration of a multi-crate fix. Adapter now matches `cursor.rs:138-187`: detail becomes `"Read /abs/path"`, `"Bash <cmd>"`, `"Grep <pattern>"`, and `metadata.command` carries the per-target signature consumed by `raw_event_key`. 2 regression tests added.


## v8.99.7 (2026-05-04)
- fix(droid): default to `--skip-permissions-unsafe` in non-read-only mode. `--auto high` still hit "insufficient permission to proceed" failures during headless aid runs and droid itself recommended escalation in the failure text. aid worktrees are sandboxed by branch and the caller has opted into autonomous orchestration, so the adapter now aligns with how aid already invokes other agents (`gemini -y`, `cursor --trust`). Read-only mode keeps using `--use-spec` and must not be silently upgraded.


## v8.99.6 (2026-05-03)
- fix(custom-agent): `CustomAgent::kind()` now returns `AgentKind::Custom` instead of always claiming `Codex`, so per-BYOK stats and rate-limit markers stop being misattributed to codex. The dead `AgentKind::Custom` branches in `background.rs:547` and `skills.rs:266` are finally live.
- fix(custom-agent): `build_command` mutates the prompt with the read-only / result-file prefix (mirroring opencode), so audit-report tasks dispatched to BYOK agents actually see the "DO NOT modify files except result.md" instruction. Previously the prefix was dropped on the floor and weak models silently dumped unstructured text on stdout.
- feat(byok): generated agent TOML now sets `streaming = true` + `output_format = "jsonl"` and the bash wrapper passes `--format json` to opencode, so the structured event stream reaches `aid show` and the TUI instead of arriving as a single trailing blob.
- feat(byok): `protocol = "openai"` manifests now emit `delegate_to = "opencode"` + `forced_model = "<id>/<model>"`. The new `OpenCodeOverlayAgent` (`src/agent/opencode_overlay.rs`) wraps `OpenCodeAgent` with the model pre-pinned, so mimo and other openai-protocol BYOK agents inherit opencode's read-only enforcement, result-file plumbing, and rate-limit handling for free instead of going through the bash wrapper.
- feat(show): `aid show <task-id>` and `aid show --result` surface a "Structured audit result missing" banner with a retry hint when an audit-style prompt finishes without producing `result.md`, instead of rendering the truncated raw agent log. New helper `report_mode::prompt_is_audit_report()` keeps the detection in one place.
- fix(gemini): the gemini adapter sets `GEMINI_CLI_TRUST_WORKSPACE=true` on the spawned command (unless the caller has already set it), so headless runs inside aid worktrees stop getting silently downgraded to "default" approval mode. Tests cover both the default-injection and override-respect paths.
- compat: existing BYOK installs need `scripts/aid-byok-apply.sh <manifest>` to regenerate `~/.aid/agents/<id>.toml` — the new `delegate_to` / `forced_model` / streaming flags only land via re-apply.


## v8.99.5 (2026-05-03)
- feat(gemini): auto-detect latest gemini model from task DB instead of hardcoding gemini-2.5-flash. New `Store::latest_default_model()` queries the most-recent successful task's model; pricing fallback now picks gemini-3-flash-preview by default and `aid config agents` shows a `Recent:` line listing observed models that are not in the static registry. Adds explicit gemini-3.x preview pricing entries (`gemini-3.1-pro-preview`, `gemini-3-flash-preview`, `gemini-3-flash-lite-preview`) and version-agnostic `flash`/`pro`/`flash-lite` aliases. The legacy `gemini-2.5-*` entries are preserved for historical task lookups.
- feat(config): `aid config agents` silently refreshes `~/.aid/pricing.json` from `https://aid.agent-tools.org/api/pricing` when the file is missing or older than 24h; gated by `cfg(not(test))` and overridable via `AID_NO_PRICING_REFRESH=1`.
- refactor(cost): split `src/cost.rs` into `src/cost/{mod.rs,pricing_builtin.rs}` to keep each file under the 300-line cap; pricing-table substring matchers now live in `pricing_builtin::for_model_lower`.


## v8.99.4 (2026-05-01)
- fix(watcher): include codex command in loop-detector key for ToolCall events — fixes false-positive loop kills when codex runs many distinct shell commands sharing an 80-char truncated prefix (e.g. `nl -ba <different-paths>`); same class as v8.99.3's FileWrite fix


## v8.99.3 (2026-05-01)
- fix(codex): stop false-positive loop kills when bursty file_writes are 80-char-truncated to the same prefix — LoopDetector now keys on raw paths with a 15-write threshold, while non-file_write events still trip on 8/10 identical untruncated keys (#125)
- fix(codex): tighten command-output classifier — `error[E<digits>]` line-prefix, `test result: FAILED`, and line-anchored `FAILED` only; substring matches in vendored crates / rg output no longer create fake Error events
- fix(tui): surface the real failure cause in the Reason column — pick the Error event whose detail matches a trigger phrase (`stuck in a loop`, `apply_patch`, `command failed`, `rate limit`, `killed:`, `task killed`, `exceeded ceiling`) before falling back to the first Error
- feat(watcher): on loop-kill, best-effort scan captured stderr for `apply_patch verification failed` and append it to the kill detail so the actual codex error reaches the board


## v8.99.2 (2026-04-30)
- feat(byok): add `aid byok` subcommand (`apply`, `remove`, `probe`, `example`, `doc`) — wraps the embedded BYOK shell scripts so cargo-installed users get the full opencode custom-provider flow without cloning the repo. The raw `scripts/aid-byok-*.sh` entry points remain as a lower-level fallback; env overrides (`OPENCODE_CONFIG_DIR` / `OPENCODE_AUTH_DIR` / `AID_HOME`) and exit codes are identical.


## Unreleased
- feat(byok): add bash+jq BYOK provider scaffolding for opencode custom providers, including apply/probe/remove scripts, a MiMo example manifest, sandboxed script coverage, and user docs for routing OpenAI-compatible providers through generated aid custom agents.


## v8.99.1 (2026-04-28)
- fix(commit): skip markdown bullets in rescue commit subject (#122, #123) — `extract_task_summary` now skips lines starting with `- `, `* `, `+ `, or `<digits>. ` in both the `[Task]`-section parser and the fallback loop. When neither pass yields a usable line, falls back to a generic `agent commit (task <task-id-short>)`. Previously, when a brief lacked an explicit `[Task]` header, the rescue commit subject would be the first injected `[Team Knowledge]` markdown bullet, truncated to 60 chars.


## v8.99.0 (2026-04-28)
- fix(watcher): kill process group + bound stderr drain in kill paths (#116, #117) — `watch_streaming` kill paths (idle timeout, cost ceiling, stuck-loop detection) now `force_kill_process_group` before draining stderr, and every stderr-capture handle await is wrapped in a 2s timeout via the new `drain_stderr_capture` helper. Previously, descendant processes kept the stderr pipe open after a kill, blocking `watch_streaming` from returning, leaving the task status stuck on `Running` and `aid watch --quiet` hung indefinitely. Extracted `force_kill_process_group` / `cleanup_process_group` into a shared `crate::process_group` module.
- fix(codex): include worktree git metadata in sandbox writable roots (#115, #119) — when codex is dispatched into a git worktree, `build_command` now resolves `<dir>/.git`, parses the `gitdir:` line, and appends `-c sandbox_workspace_write.writable_roots=[<canonical-metadata-path>]` so `git add` / `git commit` inside the codex sandbox can write to the parent repo's `.git/worktrees/<name>/index.lock`. Regular repos and missing `.git` no-op cleanly. Removes the rescue-commit churn that polluted git history with garbled messages.
- fix(worktree): protect active worktrees from prune + expose --json/--active (#114, #120) — `aid worktree prune` now reads `.aid-lock` and skips any worktree whose pid is alive, regardless of age. `aid worktree list --json` emits structured per-worktree records (`path`, `branch`, `active`, `lock_pid`, `lock_task_id`, `modified_age_secs`) for external tooling. `aid worktree list --active` filters human output to live-locked worktrees. README documents the `.aid-lock` contract for external cleanup tools.


## v8.98.0 (2026-04-28)
- feat(worktree): relocate aid-managed worktrees from `/tmp/aid-wt-{branch}` to `~/.aid/worktrees/{project-hash}/{branch}` so macOS `/tmp` cleanups no longer destroy in-progress work. Project ID is `{repo-basename}-{8-hex-hash-of-canonical-path}` to prevent same-basename repos from colliding. Old `/tmp/aid-wt-*` paths are still recognized by `aid worktree prune` and `aid clean --worktrees` for cleanup of pre-upgrade worktrees.
- fix(worktree): harden sandbox checks across `clean`, `merge_git`, `run_verify`, and `worktree_gc` — `is_aid_managed_worktree_path` now normalizes paths before prefix matching, rejecting traversal-shaped paths like `~/.aid/worktrees/../../etc`. Added a sandbox guard to `worktree_gc::remove_worktree_path` that previously ran `git worktree remove` on any DB-stored path without verification.
- fix(worktree): `aid run` invoked from inside a linked worktree now derives `{project}` from the main repo (via `git rev-parse --git-common-dir`) instead of the linked-worktree basename, so the resulting worktree lands under the correct project directory.
- chore(agents): hide `claude` from the default agent registry to keep `aid run auto` selection focused on agents with reliable headless execution.
- fix(test): update `retry_uses_fallback_when_rate_limited` to use Copilot instead of Claude in its pinned detected-agent set, since Claude was removed from the fallback chain in the same change above.


## v8.97.0 (2026-04-27)
- fix(tui): the FAIL "Reason" line now surfaces the FIRST Error event (the trigger), not the LAST. On cascade failures (loop kill → process failed → rescue → verify failed) users were seeing "Reason: Failed during verification ..." even though the real cause was the loop kill — making it look like verify failure was the trigger when it was just a downstream symptom.


## v8.96.0 (2026-04-27)
- fix(droid): stop emitting duplicate ToolCall events for `tool_result` and `tool_use` — these are already paired with `tool_call` and were doubling the LoopDetector input, causing false-positive loop kills (~5 legit reads → 10 events with detail "Read" → kill)
- fix(tui): render tool calls concisely in the Output tab — known primary keys (`file_path`, `path`, `directory_path`, `url`, `command`, `pattern`, `query`, `prompt`) are surfaced as `[Tool] <value> (k=v, ...)` instead of dumping the raw single-line JSON; unknown shapes still fall back to JSON, capped at 160 chars with an ellipsis


## v8.95.0 (2026-04-27)
- fix(droid): use `--append-system-prompt-file` for context files instead of `-f` (which means "read prompt from file" in droid and silently broke multi-context dispatches)
- fix(droid): `--read-only` now uses `--use-spec` (true read-only / spec mode) instead of `--auto low` (which still allowed file modifications)
- feat(droid): wire `RunOpts.session_id` to droid's `-s` flag for session continuity
- chore(droid): map `opus` shorthand to `claude-opus-4-7` (droid's own default), was stale at 4-6
- fix(worktree): re-anchor reused worktrees to the requested branch when an agent ran `git checkout` and steered HEAD elsewhere — was silently letting commits land on the wrong branch (#113)
- feat(stop): add `aid stop --retry-tree <id>` to cancel a whole retry tree in one call — resolves the argument to the chain root, walks every transitive descendant, stops every non-terminal member; composes with `--force` (#112)


## v8.94.0 (2026-04-20)
- feat(reply): new `aid reply <task-id> <message>` command — persists messages in a new `task_messages` SQLite table, PTY monitor delivers them to the agent's stdin and records ack when the agent produces output after delivery. `aid steer` now routes through the same persisted path.
- feat(unstick): new `aid unstick <task-id>` command — manual recovery for hung tasks. New `TaskStatus::Stalled` variant plus an `IdleDetector` policy module; the PTY monitor auto-nudges at warn threshold and escalates to `Stalled` past the escalation threshold.
- feat(batch): `aid batch` auto-prunes aid-owned worktrees when tasks complete successfully. Failed and shared worktrees are preserved. Opt-out via `.aid/project.toml`'s new `keep_worktrees_after_done = true`.
- feat(batch): on GitButler-active repos, `aid batch` completion and `aid watch --quiet --group` now print the `aid merge --lanes --group <wg-id>` merge-back hint alongside the existing `aid merge --group` suggestion.
- feat(batch): first `aid batch` invocation in a GitButler repo without `.aid/project.toml` integration prompts once to enable `gitbutler = "auto"`. Non-interactive / `--yes` / `--no-prompt` contexts skip the prompt; a `suppress_gitbutler_prompt = true` marker prevents re-prompting after a decline.
- feat(group): `aid group delete --cascade` deletes the group's member tasks transactionally rather than orphaning them. Without `--cascade`, the count of still-tagged historical tasks is printed with a pointer to `--cascade`.
- feat(merge): `aid merge --force` unblocks FAIL-status tasks that verify failed but have a clean working tree. Previously required hand-running `git merge`.
- fix(batch): `dir = "."` in a batch TOML now resolves relative to the TOML file's parent directory instead of the runtime's inherited cwd. First-wave tasks no longer fail with `Not a git repository: /tmp/.`.
- fix(background): missing agent binary now fails fast on the background dispatch path with the same clear preflight error the foreground path gives (GH#89). Shared `ensure_agent_binary_available` helper lives in `src/agent/mod.rs` and is called from both paths.
- fix(tests): workspace_dir test isolation — `/tmp/aid-wg-{id}` is now test-isolated via `AidHomeGuard` so parallel tests sharing workgroup IDs don't race on the same filesystem path. Production behavior unchanged.
- fix(tests): agent fallback tests now deterministic on CI hosts without agent binaries on PATH — new `DetectAgentsGuard` pins `detect_agents()` return value per-thread under `cfg(test)`.
- fix(clippy): clear 28 pre-existing `cargo clippy -- -D warnings` lints (rust-1.93 and rust-1.95 strictness). CI's build job is now green for the first time in several releases.
- docs: add `docs/gitbutler.md` covering integration modes, the batch → review → `aid merge --lanes` pipeline, the `AID_GITBUTLER=0` escape hatch, troubleshooting, and the `keep_worktrees_after_done` knob.


## Unreleased
- fix(gitbutler): completed worktree tasks now auto-prune their aid-owned worktrees by default when the branch has committed changes, while preserving failed tasks, shared worktrees, and projects with `keep_worktrees_after_done = true`
- fix(batch): `aid batch` now offers a one-time GitButler enable prompt for detected GitButler repos without `.aid/project.toml` integration, with `suppress_gitbutler_prompt = true` and `--yes` / `--no-prompt` escape hatches for non-interactive runs
- fix(gitbutler): batch completion and `aid watch --quiet --group` now surface the GitButler lane merge-back path via `aid merge --lanes --group <wg-id>`
- docs: add `docs/gitbutler.md` covering modes, batch review flow, `AID_GITBUTLER=0`, troubleshooting, and `keep_worktrees_after_done`

## v8.93.0 (2026-04-18)
- feat(release): `scripts/release.sh` now pre-flights orphan branch and orphan worktree detection. Branches merged into `main` and worktrees pointing at merged or missing branches block the release unless `--skip-hygiene` is passed. Dry-run mode only warns.
- feat(hygiene): new `scripts/session-preflight.sh` surveys repo health at session start — fetch, ahead/behind vs `origin/main`, dirty count, aid zombie tasks, aid worktrees for current repo, /tmp disk usage. Wired as a Claude Code SessionStart hook when `.claude/settings.json` enables it locally.
- docs: `docs/ux-debt.md` records 14 UX debt items grouped by severity plus five non-negotiable principles (resource lifecycle, path-relative-to-file, cross-repo safety, error translation at config layer, board truthfulness) for the v9.0 overhaul.
- docs: `docs/roadmap.md` and `docs/design/reply-unstick-spec.md` track the unreleased port work (reply/unstick/GH#89 background preflight) and the v9.0 plan. The reply/unstick feature spec is preserved for the follow-up port — see `ai-board` item `wi-273e`.


## v8.92.0 (2026-04-17)
- fix(verify): detect when a task prompt declares new files (`Create a NEW file: <path>`) but the resulting commit does not add them — verify now fails with the missing paths instead of silently passing (closes #103)
- feat(doctor): new `aid doctor` sub-command lists prunable worktrees and deletable merged/rebased branches under aid-managed prefixes; `--apply` runs `git worktree prune` + `git branch -d` (never `-D`)
- feat(auto-gc): opt-in auto cleanup of fully-merged task worktrees + branches on task/group completion via `--auto-gc` flag or `aid_gc = "auto"` in `.aid/project.toml` (closes #104)


## v8.91.1 (2026-04-17)
- fix(rescue): never amend tagged release commits — creates a new commit on top instead when HEAD has any tag (closes #102)
- fix(rescue): honor pre-task dirty-file baseline so the user's pre-existing uncommitted work is never staged/committed by rescue
- fix(rescue): exclude aid-internal artifacts (`.aid/`, `result-t-*.md`) from rescue staging
- fix(rescue): baseline handles rename/delete/kind-transition status lines correctly (path-only match)


## v8.91.0 (2026-04-16)
- refactor: split delivery assessment from verify status and persist it as first-class task metadata, including migration of legacy hollow-output and empty-diff states
- refactor: add a shared worktree snapshot boundary and reuse it across dirty checks, post-run settlement, commit, and rescue flows
- refactor: extract lifecycle phase decisions for teardown, escape checks, worktree settlement, verify/scope handling, checklist handling, and task post-processing
- fix: isolate agent rate-limit marker tests and ignore local `.aic/` audit artifacts so release status checks stay clean
- chore: unblock release gates by sharing Gemini-family support code through one module path and making the current clippy warning policy explicit


## v8.90.0 (2026-04-16)
- fix: `aid board` anti-poll enforcement strengthened — blocked states no longer output board data, repeat limit lowered to 1, hard blocks exit with code 1, hints include running task IDs


## v8.89.0 (2026-04-14)
- fix(#102): `should_rescue_path` no longer excludes `result-*.md` files — audit/cross-audit tasks that write result files are now properly rescued instead of triggering a guaranteed dirty-worktree FAIL
- fix(#102): `persist_result_file` now runs before Failed-task worktree cleanup, so result files are saved to `~/.aid/tasks/<id>/` while the worktree still exists


## v8.88.0 (2026-04-14)
- fix(#99): `prompt_scan.rs` no longer panics on multi-byte UTF-8 characters (em-dashes, arrows, etc.) in context files during `--dry-run`. Replaced byte-based `truncate()` with char-based truncation in `truncate_snippet`.
- fix(#97): batch cost total no longer double-counts — was exactly 2x the real sum because `waiting_ids` and dispatched `task_ids` overlapped. Now deduplicates before summing.
- fix(#96): `read_only = true` + `worktree` combination in batch TOML is now caught at parse/dry-run time with a clear error, instead of silently failing at dispatch after 30+ minutes.
- fix(#100): batch `--parallel` no longer serializes same-agent tasks. The auto-concurrency cap was limited to unique agent count (1 for all-codex batches); now uses CPU-based `recommended_max_concurrent` (4-24) capped at task count.
- fix(#101): `aid group finding add` no longer fails when called by codex agents in background tasks. Stopped auto-reading stdin (which is `/dev/null` in background) when content arg is missing; now requires explicit `--stdin` flag.


## v8.87.0 (2026-04-12)
- fix(#95): stop silent data loss when agents forget to `git add` new files. aid already ran `rescue_untracked_files` post-agent, but the defense had four gaps: it only handled `??` untracked files (modified-but-unstaged tracked files fell through), it amended the last commit and silently failed when the agent made zero commits, `git status --porcelain` collapsed fully-untracked directories to `src/` hiding individual files, and there was no final assertion before marking the task DONE. Now `rescue_dirty_worktree` (new, in `src/commit/rescue.rs`) covers both untracked and modified tracked files, uses `--untracked-files=all`, creates a fresh commit when HEAD is empty, and emits loud milestone events. A shared `post_agent_dirty_worktree_cleanup` helper runs rescue → retry → final assertion on BOTH the foreground (`aid run`) and background (`aid run --bg`) paths; if the worktree is still dirty after rescue and retry, the task transitions to Failed with a listing of remaining paths instead of silently losing them on worktree cleanup. Read-only audit tasks bypass the assertion by design. The injected `[Git Staging Rule]` prompt wording is now explicit: agents are told to run `git status --porcelain` before every commit and that any task leaving unstaged files will FAIL. Closes #95.
- feat(#98): opt-in `--audit` flag on `aid run` that dispatches `aic audit <task-id>` as a foreground subprocess when a task reaches DONE. Captures verdict (`pass` / `fail` / `error` / `skipped`) and report path as task metadata (`audit_verdict`, `audit_report_path`) and surfaces `Audit: <verdict> (report: <path>)` in `aid show` output when populated. Graceful degradation when `aic` is not on PATH — warning logged, verdict set to `skipped`, task status unaffected (audit is strictly informational; parent task status never changes based on auditor verdict). Configurable via `[audit] auto = true` in `.aid/project.toml` for per-project auto-audit, with a `--no-audit` CLI escape hatch to opt individual tasks out. Batch TOML supports `audit` at `[defaults]` and per-`[[task]]` levels with task-level overrides. Timeout default 5 minutes, configurable via `AID_AUDIT_TIMEOUT_SECS` up to 30 minutes. Closes #98.
- chore: split oversized touched files into submodules while fixing #98 — `src/types.rs` 795 → 67 lines (Task struct moved to `src/types/task.rs`), `src/project.rs` 581 → 296 lines (audit/team config extracted), `src/batch.rs` 575 → 170 lines (TOML schema and validate helpers extracted). Shared test env lock `crate::aic::test_env_lock` eliminates a race between `src/aic.rs` tests and `src/cmd/run_audit_tests.rs` tests that was producing flaky failures under parallel execution.


## v8.86.0 (2026-04-12)
- feat(qwen): add Qwen Code CLI (`qwen`) as a first-class aid agent. Qwen Code 0.14.x is a Gemini-CLI fork with identical stream-json output schema, so the adapter mirrors the Gemini one (stream events, tool call classification, token accounting). Default model is `coder-model`; free-tier pricing via OAuth or Alibaba Cloud Coding Plan. `aid run qwen "..."`, `aid batch` with `agent = "qwen"`, stats, board, and smart routing all work. Wired through `AgentKind`, adapter registry, selection scoring, cost table, rate limit tracking, container/sandbox matrix, and config models.
- fix(#94): strengthen worktree validation and stop running `but setup` inside task worktrees. `is_valid_git_worktree` previously accepted any git repo at the expected path — a standalone repo squatting `/tmp/aid-wt-*` would be silently reused forever, breaking merge-back. It now also requires the candidate's `git rev-parse --git-common-dir` to match the main repo's common dir AND the canonicalized path to appear in `git worktree list --porcelain` (with `/tmp` ↔ `/private/tmp` symlink aliasing handled). Separately, `run_dispatch_prepare` no longer calls `but setup` inside per-task worktrees — `but setup` requires the main worktree and the call was the most plausible trigger for the initial mutation. GitButler hooks now only wire for tasks when the main repo already has an active GitButler project; otherwise aid emits a one-shot hint telling you to run `but setup` from the main repo. Closes #94.
- chore: gitignore `.aid-verify-deps-state` and `result-t-*.md` so transient verify state and audit result files don't leak into commits.


## v8.85.0 (2026-04-11)
- fix(#91): detect nested git repos at dispatch time and warn loudly when the inner-vs-outer repo choice is ambiguous. New `--repo-root <path>` flag on `aid run` and `aid batch` (also `[defaults] repo_root = "..."` in batch TOML) to override auto-detection. Non-submodule nesting triggers a warning that names both repos, their remotes, and the exact override commands.
- fix(#92): `aid batch` / `aid run --worktree` now reconciles reused worktrees with the current branch HEAD before dispatch. When the reused worktree is behind and has no local edits, it is fast-forwarded automatically; otherwise dispatch fails with an actionable error (`aid worktree remove <branch>` hint). Verify-failure errors that were actually caused by a missing task directory inside a stale worktree now surface the real cause instead of a generic "verify failed".
- fix(#93): fresh worktrees no longer fail verify because `node_modules` / `target` / `.venv` are missing. New `setup` hook field in `.aid/project.toml`, batch `[defaults]`, and `[[task]]` — runs once per worktree (cached via `.aid-setup-done` marker) and streams output as `setup` events. When `setup` is not defined, aid falls back to symlinking well-known dependency dirs (`node_modules`, `target`, `.venv`, `venv`, `vendor`) from the main repo into the worktree, gated by a matching project file. Disable with `--no-link-deps` on `aid run` or `[defaults] worktree_link_deps = false`. Verify failures in fresh worktrees now append a hint pointing at the `setup` field.


## v8.84.0 (2026-04-10)
- fix(batch-retry): `aid batch retry <wg>` now serializes retried tasks that share a worktree. Tasks are bucketed by `(worktree_path, worktree_branch)`; buckets with more than one task dispatch sequentially and wait for each task to reach a terminal status before starting the next. Distinct worktrees still retry in parallel. Previously, shared-worktree tasks all dispatched concurrently and trampled each other.
- fix(commit): post-task `auto_commit` no longer scoops `.aid-lock`, `result-*.md`, or `aid-batch-*.toml` into stray commits. `git add -u` uses pathspec exclusion, untracked-file detection filters `result-*.md`, and the commit is skipped entirely via `git diff --cached --quiet` when nothing substantive is staged. Eliminates the "sandwich auto-commit" noise that every feature branch used to accumulate.


## v8.83.0 (2026-04-10)
- feat(gitbutler): opt-in GitButler integration. New `[project] gitbutler = "off" | "auto" | "always"` field, auto-detected by `aid project init` when the `but` CLI is present.
- feat(gitbutler): per-dispatch worktree integration — `but setup` runs in the worktree, Claude Code agents get `.claude/settings.local.json` with `but claude pre-tool|post-tool|stop` hooks, and non-Claude agents get an on-done `but -C <wt> commit -i` chained into `args.on_done`. Gated on `AID_GITBUTLER=0` escape hatch.
- feat(gitbutler): `aid merge --group <wg-id> --lanes` applies each task branch as a GitButler virtual branch lane instead of sequentially `git merge`-ing them, so a whole batch becomes a single reviewable workspace via `but status` / `but apply` / `but unapply`. Worktrees are preserved in `--lanes` mode.
- fix(background): `build_on_done_command` now routes commands containing shell metacharacters (`&&`, `||`, `|`, `;`, `>`, `<`, backticks, `$(`) through `sh -c` instead of naive `split_whitespace` + `Command::new`. Makes chained on_done commands actually work for any aid user, not just GitButler.
- fix(merge): `--lanes --check` and `--lanes --target` now return clear errors instead of silently ignoring the flag; `--lanes` without `--group` still errors cleanly. All three combinations have unit tests.
- fix(merge): `aid merge --group --lanes` now honors `AID_GITBUTLER=0` and the project `gitbutler` mode — previously the env var only gated dispatch hooks, letting `--lanes` still run.
- docs: new "GitButler Integration (optional)" section in CLAUDE.md covering modes, per-task behavior, escape hatch, and `--lanes` post-batch assembly.


## v8.82.0 (2026-04-09)
- fix: resolve relative `dir` and `context` paths in batch TOML against the batch file's location, not CWD


## v8.81.0 (2026-04-09)
- feat: Insights dashboard — `aid stats --insights` shows activity by day/hour, top sessions, overview totals with ASCII bar charts (H7)
- feat: Credential pool — `~/.aid/credentials.toml` for multi-key rotation per provider (round_robin/fill_first/least_used), `aid credential list` CLI (H2)
- fix: Rate-limit false positives — removed 503/payment from rate-limit classification, reduced TTL to 5min, auto-clear on success (#90)


## v8.80.0 (2026-04-09)
- feat: `aid export --sharegpt <task-id>` — export task conversations in ShareGPT JSONL format for fine-tuning (H4)
- fix: Rate-limit false positives — removed 503/payment from rate-limit classification, reduced TTL from 1h to 5min, auto-clear on task success (#90)


## v8.79.2 (2026-04-09)
- fix: `best_of` in batch no longer conflicts with running sibling copies — each copy gets unique task ID (#79)
- fix: Result file isolation — shared-dir batch tasks write to `result-{task_id}.md` instead of overwriting each other's `result.md` (#85)
- feat: `max_wait_mins` in batch TOML — WAIT tasks auto-fail after specified timeout, prevents indefinite hangs (#78)


## v8.79.1 (2026-04-09)
- fix: Smart routing 503 loop — detect "no plan" 503 errors as rate-limit, skip smart routing for rate-limited agents (#88)
- fix: `aid batch --quiet` hang — reconcile zombie tasks before polling completion, ensures exit when all tasks are terminal (#86)
- fix: Droid model shorthand mapping — map `haiku`/`sonnet`/`opus` to full model IDs required by factory-cli (#87)
- fix: Agent binary pre-flight check — fail fast with clear message when agent binary not found, instead of leaving task stuck in RUN (#89)


## v8.79.0 (2026-04-09)
- feat: Prompt injection scanning — context files and skills scanned for adversarial patterns (role hijacking, system prompt injection, invisible Unicode, XML tag injection) with warnings
- feat: Smart model routing — automatically uses cheaper models for simple prompts without --budget flag, configurable via `selection.smart_routing` (default: enabled), conservative heuristic (length, word count, code blocks, keywords)
- feat: Shared `embed_context_in_prompt` helper — context files now embedded in prompts for codex, cursor, oz, and codebuff agents (previously silently dropped)
- fix: Cursor read-only mode now passes `--trust` flag — fixes workspace trust prompt blocking plan-mode tasks
- fix: Oz read-only mode — added prompt-level enforcement (was completely missing)
- fix: Rate limit detection added for cursor, claude, opencode, kilo, and oz agents — enables cascade/fallback on quota errors


## v8.78.0 (2026-04-08)
- Fix `aid board` always showing data even when anti-poll triggers — warnings go to stderr, exit code 0 (#81)
- Fix `best-of-N` output file collision — each candidate gets isolated output paths, winner's files promoted (#82)
- Fix `aid batch --quiet` zero progress visibility — new `aid_progress!` macro emits flushed lifecycle events (#83)
- Fix batch concurrency limiter: better I/O-bound defaults (cpu_count clamped 4-24), `max_concurrent` in TOML defaults, agent diversity includes fallback targets (#84)


## v8.77.0 (2026-04-08)
- Strengthen anti-polling: remove `--force` bypass hints from board messages, add 30s force cooldown, escalating resistance (hard block after 3+ force calls in 2min)


## v8.76.0 (2026-04-08)
- Add time-based anti-polling cooldown (10s) for `aid board` — blocks rapid repeated calls with actionable hints
- Add `--force` flag to `aid board` to bypass anti-polling cooldown
- Tighten fingerprint-based repeat detection threshold from 3 to 2 identical checks
- Surface ETA estimation in regular `aid board` output for running tasks (was only in `--stream` mode)
- Add progress percentage display for running tasks based on historical median duration (capped at 99%)


## v8.75.1 (2026-04-08)
- Fix batch `best_of` dispatches reusing active task IDs and harden best-result selection
- Clarify the batch TOML rename from `timeout` to `max_duration_mins` in parser errors and docs
- Stop tracking local `.aid/state.toml` so personal state no longer blocks status checks or releases


## v8.75.0 (2026-04-08)
- Add GitHub Copilot CLI as a built-in agent with setup, selection, pricing, sandbox, and usage integration
- Improve Copilot log formatting in `aid show` and summary extraction across streaming and tool boundaries
- Refresh project documentation for supported agents and scripted release flow


## v8.74.1 (2026-04-08)
- Improve streamed CLI output formatting across `aid show`, TUI, and web views
- Fix Gemini response extraction for content arrays, tool boundaries, and revision-style text events


## v8.74.0 (2026-04-08)
- Allow read-only agents to write configured `result_file` outputs
- Fix read-only mode blocking persisted result files

## v8.73.0 (2026-04-08)
- Fix batch waiting-task cleanup for active workgroups
- Persist waiting-task retry configuration correctly
- Add JSONL event streaming for `aid watch` and retry support for waiting batch tasks

## v8.72.0 (2026-04-07)
- Cherry-pick mempalace memory upgrades: tiered memory injection and compact prompt format
- Add knowledge graph CLI and store support

## v8.71.0 (2026-04-07)
- Make `watch --group` track newly added pending and waiting tasks
- Keep active workgroup tasks visible in wait and watch flows

## v8.70.0 (2026-04-06)
- Retry agents on dirty worktrees instead of auto-committing
- Clear stale worktree locks during prune
- Auto-scope conflicting `result_file` paths in batch dispatch

## v8.69.0 (2026-04-04)
- Add Claude Code as a first-class agent with auto-selection support
- Update Cursor, Gemini, OpenCode, Kilo, and Droid adapters for newer CLI versions
- Improve agent selection scoring

## v8.68.0 (2026-04-04)
- Add `aid run --iterate N --eval CMD` generator-evaluator loop
- Integrate iterate mode with batch and background flows
- Add hung-task auto-recovery and split oversized run command modules

## v8.67.0 (2026-04-04)
- Add `--prompt-file` support for long prompts in run and batch tasks
- Support batch metadata fields
- Improve failure diagnostics and stale diff/worktree recovery

## v8.66.3 (2026-04-02)
- Fix OpenCode workspace access for workgroup directories
- Fix OpenCode output parsing and rendering in `aid show` and TUI

## v8.66.2 (2026-04-01)
- Add default audit report mode: review and cross-audit tasks now auto-write `result.md`
- Prefer persisted `result.md` in `show`, TUI, and web output views
- Fix TUI/web Codex output rendering to extract final assistant messages instead of raw JSONL logs

## v8.66.1 (2026-04-01)
- Fix Codex CLI v0.118.0 non-PTY runs hanging when stdin stays open
- Preserve `stopped` task status so timeout/completion writes do not overwrite manual stop

## v8.63.0 (2026-03-26)
- Detect output file conflicts in batch analyze (bail on guaranteed data loss)
- Auto-suffix conflicting output paths in parallel batch dispatch
- Expand file path detection to 16 extensions (md, json, toml, yaml, etc.)

## v8.62.0 (2026-03-26)
- v8.62.0: Support gemini-cli 0.35+ stream-json format
- Support gemini-cli 0.35+ stream-json format

## v8.61.0 (2026-03-26)
- v8.61.0: Fix changelog for crates.io installs + prominent upgrade banner
- Fix embedded changelog for crates.io installs

## v8.60.0 (2026-03-26)
- v8.60.0: Batch TOML parity with aid run flags
- Add missing `aid run` flags to batch TOML support. Currently
- Add missing batch TOML run flag support
- Custom ID conflict handling: block running, auto-suffix terminal

## v8.59.0 (2026-03-26)
- v8.59.0: Allow human-readable custom task IDs
- chore: auto-commit changes to .aid-lock
- Allow custom task IDs in dispatch flows

## v8.58.0 (2026-03-26)
- v8.58.0: Improve batch init template and changelog embedding reliability

## v8.57.0 (2026-03-26)
- v8.57.0: Fix TUI/web output display for custom agents
- Fix TUI/web "No output available" for custom agents with plain-text logs

## v8.56.0 (2026-03-26)
- v8.56.0: Show error reasons for failed tasks on board

## v8.55.0 (2026-03-26)
- v8.55.0: Code Health Round 4 — split 4 oversized files
- Split run_prompt into run_process and run_prompt_helpers modules
- Split src/tui/ui.rs (453 lines) into focused modules. Target
- Split show command into helpers, JSON, and test modules
- Split TUI ui into ui_detail and ui_tree modules
- Split agent module into env helpers and tests submodules

## v8.54.0 (2026-03-26)
- v8.54.0: Checklist Wave 2 — output scanning, auto-retry, show display
- feat: checklist Wave 2 — output scanning, auto-retry, show display
- Implement checklist output scanning in src/cmd/checklist_sca

## v8.53.0 (2026-03-26)
- v8.53.0: Sprint contracts — --checklist prompt injection (Wave 1)
- feat(run): add checklist prompt injection
- v8.52.0: Full output by default, read_only background fix, --json output field
- Preserve background read-only runs and AID_HOME
- Make show and output default to full content
- v8.51.0: Untracked file rescue, git staging guard, batch [[task]] alias, board anti-polling
- feat: rescue untracked files before verify, reorder background lifecycle
- fix: accept [[task]] alias in batch TOML, exit on repeated board polling
- Add git staging guard to writable prompts
- Add untracked file rescue helpers
- v8.50.0: Finding API, pending reason, read_only fix, idle timeout
- chore: remove stale aid-lock
- chore: auto-commit changes to .aid-lock
- chore: auto-commit changes to .aid-lock
- chore: auto-commit changes to .aid-lock
- Implement GitHub issue #68: expose pending-timeout reason in
- Add finding get/update commands and review fields
- fix codex read-only findings writes
- feat: increase default idle timeout to 300s and add per-agent config
- v8.49.0: Worktree safety and CLAUDE.md overhaul
- docs: update CLAUDE.md with full CLI coverage
- fix: prevent worktree contention from concurrent agent access
- v8.48.0: Reliability, dispatch intelligence, and UX polish
- Remove unused PTY idle-timeout constant
- Add configurable idle timeouts for runs and batches
- Skip rate-limited agents before batch dispatch
- Track new workgroup tasks during wait
- Fix GH#58: `aid board` anti-polling is too aggressive — reje
- Update Cargo.lock for v8.47.0
- v8.47.0: Codex CLI v0.116+ compatibility and TUI polish
- v8.46.0: UX fixes from dogfooding
- Add --limit flag to `aid board` to control how many tasks ar
- Reject unknown top-level batch keys
- Suppress dir warning for non-writing runs
- Reject unknown batch TOML fields
- v8.45.0: Project runtime state file (.aid/state.toml)
- chore: auto-commit changes to src/store/queries/state_queries.rs
- Refresh project state after task completion
- Inject recent project state into run prompts
- Add project state CLI command
- Create src/store/queries/state_queries.rs (~100 lines) with
- Add project state management module
- docs: add Show section to CLAUDE.md for research task output
- v8.44.0: Research task output improvements for aid show
- Relax research output truncation
- Auto-save research task output after completion
- Show research findings for no-change tasks
- v8.43.0: Fix read_only batch false positive merge conflict warning (GH#60)
- v8.42.0: Context pollution reduction — summary tools + smart skill injection
- feat: skip skill methodology/gotchas for short prompts (<200 chars)
- feat: summary-only tool injection — name + description, no command/args
- v8.41.0: Smart tool injection + per-category agent routing
- Track task categories for category-aware agent history
- Filter toolbox injection by task category
- v8.40.0: Fix cascade fallback for quota exhaustion (GH#57)
- fix: cascade fallback for gemini quota exhaustion (GH#57)
- chore: add GitHub issue templates (bug report + feature request)
- v8.39.0: Fix stats panic (GH#52), zombie tasks (GH#53), pending dispatch (GH#54)
- fix batch slot refill latency for pending tasks
- Auto-fail stale running tasks after 24h
- Fix stats panic on zero-duration tasks
- docs: update CLAUDE.md with v8.38.0 features (worktree prune, context sync)
- v8.38.0: Worktree context sync (GH#51), worktree prune, batch/background splits
- refactor: split batch serde and interpolation helpers
- Refactor background process and spec helpers
- Sync missing context files into worktrees
- Add stale worktree prune command
- v8.37.0: Code health + UX — run.rs split, ETA, quota-aware scheduling, auto-commit
- refactor(run): extract post-run lifecycle flow
- Prevent dispatching rate-limited agents
- Add ETA estimates for running board tasks
- improve merge auto-commit messages and staging
- docs: update CLAUDE.md with v8.36.0 features
- v8.36.0: Stats dashboard, merge target, tool team, Cargo.lock sync, 4 bug fixes
- Support comma-separated batch fallback agents
- Treat 402 payment errors as fallback eligible
- Accept string values for batch list fields
- fix(run): restore full output fallback from logs
- add aid stats command
- Add target branch support to aid merge
- fix merge Cargo.lock drift before worktree merge
- Add team lookup to tool show and test
- v8.35.0: Composer-2 default, output fix, batch fallback, agent config
- Add per-agent default model configuration
- Set Cursor composer-2 as default model
- Fix batch auto fallback agent selection
- fix(show-output): merge cursor assistant deltas
- fix: VFAIL keeps Done status — stop downgrading to Failed
- v8.34.0: Auto-sequence shared-worktree batch tasks + prompt size warning
- Auto-sequence shared batch worktrees
- Add team toolbox: configurable tools injected into agent prompts
- chore: auto-commit agent changes before merge
- Remove duplicate ToolAction enum, use cli_actions::ToolAction in tool.rs
- task A
- release: v8.32.0 — Python verify auto-detection
- Add Python verify auto-detection
- release: v8.31.1 — default TUI, foreground task visibility
- fix: sort task IDs in TUI group filter test for deterministic ordering
- fix: keep foreground tui tasks visible under group filter
- Default bare aid to board
- chore: remove accidentally committed build artifacts
- task A
- release: v8.31.0 — verify enforcement, quota rescue, rate limit quality, spawn logging, pending timeout
- fix: update verify retry test for enforce_verify_status behavior
- chore: auto-commit agent changes before merge
- fix: timeout stale pending tasks
- Fix: tasks that passed verify but failed due to quota exhaus
- fix: fail tasks when verify fails without retry
- Fix: when agent process fails to spawn, write an error event
- fix: clean saved rate limit markers
- release: v8.30.1 — batch [defaults] group support, close #42 & #33
- fix: support group field in batch [defaults] for workgroup assignment (#42)
- fix: add oz & droid to setup agent detection and rate_limit list
- release: v8.30.0 — Web UI v2
- Add web task action and diff endpoints
- Add task detail actions and diff tab
- release: v8.29.3 — code health round 3
- refactor: code health round 3 — extract run/prompt tests and helpers
- Extract the `#[cfg(test)]` test block from `src/cmd/run_prom
- Extract run command tests into run_tests module
- task B
- task A
- release: v8.29.1 — batch workgroup override (GH#40)
- Add batch workgroup override flag
- release: v8.29.0 — merge safety & batch analysis
- Add merge check mode and post-merge group verify
- add batch file overlap analysis
- release: v8.28.2 — fix output file enforcement (GH#37, GH#39)
- Fix output post-processing fallbacks
- release: v8.28.1 — dev environment container mode
- Add reusable dev container execution mode
- release: v8.28.0 — shared batch directory + changelog fix
- Add shared batch directory support
- docs: update README — version badge, new agents, sandbox section
- fix: aid changelog no longer shows other repo's tags
- fix: panic on multi-byte chars in prompt preview truncation
- release: v8.27.2 — code health round 2: split cli, config, watcher
- split cli command definitions into modules
- split watcher helpers into focused modules
- refactor(config): split config command modules
- release: v8.27.1 — code health: split 3 oversized files
- Split src/main.rs (739 lines) by extracting the command disp
- Split CLI command dispatch out of main
- Split src/cmd/show_output.rs (836 lines) into focused format
- Split aid show output formatters into focused modules
- Split src/store/queries.rs (807 lines) into focused query mo
- split store query modules
- fix: include updated Cargo.lock for v8.27.0
- release: v8.27.0 — container sandbox for agent isolation
- - [Review Checklist](knowledge/review-checklist.md) — Pre-ac
- feat: add container sandbox run option
- release: v8.26.1 — single source of truth for agent lists
- refactor: derive charts AGENTS from AgentKind::ALL_BUILTIN
- - [Coding Conventions](coding-conventions.md) — File structu
- Unify built-in agent metadata on AgentKind
- release: v8.26.0 — skill scripts with structured metadata
- Add script metadata parsing and structured injection to the
- Add skill script metadata injection
- release: v8.25.1 — fix 4 GitHub issues (#30-#35)
- Fix GH#34: opencode crashes when sibling task context is inj
- Fix GH#31: `read_only = true` tasks should NOT auto-commit a
- Fix GH#32: Warn when multiple batch tasks target the same `d
- task A
- task A
- task A
- chore: auto-commit agent changes before merge
- - [Coding Conventions](coding-conventions.md) — File structu
- fix: correct test indentation in stop.rs
- Fix `aid stop` and zombie detection to properly kill agent p
- Fix the `aid changelog` command in src/cmd/changelog.rs and
- Fix process leaking in the PTY bridge. When a PTY-spawned ag
- release: v8.24.1 — changelog anywhere + cursor log cleanup
- fix: add build.rs for embedded changelog
- release: v8.24.0 — batch & UX polish
- Add two new flags to `aid show`:
- Add summary and file filters to aid show
- Fix auto-commit failing on empty git repos (repos with no HE
- Handle auto-commit in repos without HEAD
- Make `aid watch --quiet` less verbose by suppressing milesto
- Suppress quiet wait milestone progress output
- Change droid's default auto approval level from "medium" to
- agent: raise droid auto approval to high
- release: v8.23.0 — skill system v2 with folders, gotchas, and scripts
- fix: add missing test files from skill folder worktree
- Upgrade the skill system to support folder-based skills with
- release: v8.22.1 — add aid changelog command
- Add changelog subcommand for release history
- release: v8.22.0 — batch power-ups & cost visibility
- Add `.env` forwarding to agent subprocesses.
- Add synthetic progress events for droid agent (and any agent
- Add aid cost reporting command
- Add batch template variable interpolation
- Preserve partial work on retry by default
- release: v8.21.14 — custom agent docs clarification
- fix: clarify custom agents are non-interactive CLIs, not Claude Code
- feat: add --full flag to show --output and aid output
- chore: update Cargo.lock for v8.21.12
- fix: auto-commit message uses [Task] section instead of shared context
- release: v8.21.12 — performance + test subprocess leak fix
- Auto-created for batch dispatch
- Auto-created for batch dispatch
- Auto-created for batch dispatch
- release: v8.21.11 — fix GH#22 gemini tool_call name parsing
- fix: GH#22 gemini tool calls logged as 'unknown'
- release: v8.21.10 — security hardening from core audit
- fix: security hardening from core audit — 4 HIGH findings resolved
- release: v8.21.9 — zombie detection false positive fix
- fix: zombie detection false positives — waitpid ECHILD for non-child workers
- Auto-created for batch dispatch
- - [Agent System](agent-system.md) — Selection pipeline, prom
- chore: update Cargo.lock for v8.21.8
- refactor: ProcessGuard RAII subprocess abstraction + verify.rs migration
- fix: GH#27 droid/codebuff rejected in batch — replace hardcoded VALID_AGENTS with AgentKind::parse_str
- release: v8.21.6 — subprocess management perf fixes
- Auto-created for batch dispatch
- Auto-created for batch dispatch
- Auto-created for batch dispatch
- Auto-created for batch dispatch
- release: v8.21.5 — eprintln to aid output macros bulk conversion
- fix: GH#25 remove cursor from auto-skills, GH#26 batch auto-cascade for rate-limited agents
- fix: agent subprocess leak — process group isolation for all spawn paths
- Auto-created for batch dispatch
- Auto-created for batch dispatch
- fix: GH#22 gemini tool names, GH#23 auto-create group, GH#24 0B output, GH#28 judge bool
- release: v8.21.1 — fix verify process leak (GH#27)
- fix: verify process leak — process group isolation + timeout (GH#27)
- release: v8.21.0 — attention space audit + quiet mode + droid parity
- release: v8.20.9 — show-output extraction, verify isolation, auto-commit cleanup
- fix: auto-commit uses git add -u instead of -A, skips context headers in message
- fix: show-output extraction, verify isolation, batch audit safety, retry reset
- release: v8.20.8 — code health cleanup
- chore: extract inline tests to separate files — merge, selection, watcher
- chore: remove last production unwrap() in usage.rs
- chore: dead code cleanup — remove 4 dead items, 10 unnecessary annotations
- release: v8.20.7 — context_from implicit dependencies + unwrap safety
- fix: context_from creates implicit dependency in batch dispatch
- release: v8.20.6 — zero production unwrap()
- fix: remove all unwrap() from production code paths
- release: v8.20.5 — data integrity fixes
- fix: data integrity — auto-commit error events + workgroup creation rollback
- release: v8.20.4 — zero clippy warnings
- fix: eliminate all clippy warnings (11 → 0)
- release: v8.20.3 — propagate workgroup env to agent subprocesses
- fix: propagate AID_GROUP and AID_TASK_ID to agent subprocesses (#15)
- release: v8.20.2 — --dir agent isolation via GIT_CEILING_DIRECTORIES
- fix: set GIT_CEILING_DIRECTORIES to prevent --dir agent escape (#16)
- release: v8.20.1 — subprocess concurrency limits
- feat: subprocess concurrency limits for tests and runtime
- feat: [Shared Context: batch] Auto-created for batch dispatch
- feat: [Shared Context: batch] Auto-created for batch dispatch
- feat: [Shared Context: batch] Auto-created for batch dispatch
- release: v8.20.0 — Droid (Factory.ai) agent integration
- chore: auto-commit agent changes before merge
- release: v8.19.0 — agent quota + structured findings
- chore: auto-commit agent changes before merge
- feat: [Team Knowledge — ai-dispatch] - [Coding Conventions](coding
- fix: pass --cascade through BackgroundRunSpec (closes #17)
- chore: auto-commit agent changes before merge
- release: v8.18.0 — process safety, idle timeout & double-dispatch fix
- feat: v8.18.0 — process safety, idle timeout, double-dispatch fix
- release: v8.17.2 — commit message sanitization + zero warnings
- fix: strip aid tags from auto-commit messages + eliminate compiler warnings
- release: v8.17.1 — process management audit fix
- fix: reap on_done callback children to prevent process leak
- release: v8.17.0 — batch resilience + process safety
- feat: batch resilience, performance tuning, process group safety (v8.17.0)
- release: v8.16.0 — comprehensive security hardening
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- feat: <aid-team-rules> - Do NOT run cargo fmt, rustfmt, or any aut
- Harden worktree cleanup and branch reset safety
- feat: <aid-team-rules> - Do NOT run cargo fmt, rustfmt, or any aut
- feat: add sanitize module — input validation + path safety layer
- release: v8.15.2 — defense-in-depth sandbox guards + docs update
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- release: v8.15.1 — critical worktree sandbox guard
- fix: sandbox guard for worktree cleanup — prevent data loss
- release: v8.15.0 — local web UI dashboard
- feat: local web UI dashboard + batch init + show anti-polling (v8.15.0)
- release: v8.14.1 — code quality audit cleanup
- refactor: code quality audit — simplify error handling, fix fragile matching
- release: v8.14.0 — project init guidance, failure reasons, cursor-agent detection
- feat: CLAUDE.md emphasizes aid as primary dev method, session-start hints project init
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- fix: show failure reason in CLI output, detect cursor-agent binary, remove TUI hint
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- release: v8.13.0 — cursor agent overhaul, TUI failure reasons
- fix: cursor agent overhaul — standalone binary, event parsing, TUI failure reasons
- fix: correct install URL to aid.agent-tools.org
- ci: fix release workflow — use macos-15 runner (macos-13 deprecated)
- release: v8.12.0 — GitHub issues sprint, CI, repo cleanup
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- fix: remove unused imports in upgrade.rs for Linux clippy
- feat: [Team Knowledge — dev] - [Review Checklist](knowledge/review
- feat: [Team Knowledge — dev] - [Review Checklist](knowledge/review
- feat: [Team Knowledge — dev] - [Review Checklist](knowledge/review
- fix: add #[cfg(target_os = "macos")] to home_cargo_bin to fix clippy on Linux CI
- ci: build release binary instead of just cargo check
- ci: add CI workflow for push/PR — cargo check, test, clippy
- Revert "feat: <aid-project-rules>"
- feat: <aid-project-rules> - File size limit: 300 lines per file -
- Reuse batch default workgroups when present
- Add stdin and file input for findings
- feat: [Team Knowledge — dev] - [Review Checklist](knowledge/review
- chore: move batch TOMLs to .aid/batches/, gitignore that directory
- chore: repo cleanup — remove stale batch TOMLs, nanobanana-output, website dirs
- ci: add GitHub Release workflow with cross-compiled binaries
- release: v8.11.0 — prompt hardening, UX improvements, commit pollution fix
- feat: UX improvements + fix commit message pollution
- chore: remove batch dispatch file
- fix: harden prompt injection pipeline against cross-task pollution
- release: v8.10.0 — configurable pricing + command consolidation
- feat: configurable pricing + command consolidation
- fix: install script now shows aid setup + aid init next steps
- feat: add /api/pricing endpoint and fix model prices
- website: replace agent matrix with positioning cards
- docs: remove ob1 references from README
- docs: update README and website to v8.9.1
- release: v8.9.1 — caller-controlled hiboss notifications
- fix: remove auto hiboss notifications, caller-controlled only
- release: v8.9.0 — interactive approval + batch organization
- feat: hiboss Layer 1 rich notifications (v8.8.0)
- release: v8.7.1 — auto-dir + background quota cascade
- fix: improve batch help — show [defaults] fields including dir
- release: v8.7.0 — reliability & cost control
- docs: update CLAUDE.md with v8.6 project features
- release: v8.6.0 — project & budget UX overhaul
- Add project sync command
- feat: <aid-system-context> [Shared Workspace] Path: /tmp/aid-wg-wg
- feat: <aid-team-rules> - Do NOT run cargo fmt, rustfmt, or any aut
- feat: <aid-system-context> [Shared Workspace] Path: /tmp/aid-wg-wg
- feat: <aid-system-context> [Shared Workspace] Path: /tmp/aid-wg-wg
- release: v8.5.3 — code quality + UX fixes
- fix: warn when merging VFAIL tasks
- fix: --context and --scope accept space-separated values
- chore: zero clippy warnings (15 fixed across 10 files)
- release: v8.5.2 — knowledge injection quality improvements
- fix: improve knowledge injection quality — filter threshold, stop words, dedup, truncation
- chore: auto-commit agent changes before merge
- release: v8.5.1 — auto-stash merge + milestone prompt fix
- fix: auto-stash local changes before merge + clarify milestone prompt
- chore: auto-commit agent changes before merge
- chore: populate project knowledge base with 5 entries
- chore: update aid-website to v8.5.0 — add project profiles, project command
- docs: add project profiles to README, CLAUDE.md, claude-prompt.md
- release: v8.5.0 — project profiles (.aid/project.toml)
- chore: suppress dead_code warnings for ProjectConfig/ProjectAgents schema fields
- feat: <aid-system-context> [Shared Workspace] Path: /tmp/aid-wg-wg
- feat: <aid-system-context> [Shared Workspace] Path: /tmp/aid-wg-wg
- feat: <aid-system-context> [Shared Workspace] Path: /tmp/aid-wg-wg
- chore: add mod project to main.rs
- chore: auto-commit agent changes before merge
- release: v8.4.0 — agent UX guardrails + team rules
- feat: team rules — always-injected behavioral constraints
- fix: UX improvements — parse hint, workspace tag, reuse test canonicalize
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-f624 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-f624 Use this direct
- fix: replace global Mutex with thread_local for test isolation
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-78d1 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-78d1 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-78d1 Use this direct
- feat: hiboss notification channel + fix --id FK constraint
- docs: update website for v8.3.0 — stop, kill, steer commands
- v8.3.0: Live Task Control — stop, kill, steer
- v8.2.0: Custom IDs, Cursor CLI Upgrade, Work Scope Verification
- v8.1.0: Model-Level Scoring, Task Pre-creation, Rate Limit Auto-clear
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-aae8 Use this direct
- v8.0.0: Programmable Orchestration — validation, structured diff, loop detection
- v7.9.1: binary size 67% reduction + SQLite index optimization
- perf: add SQLite indexes on hot query paths + fix compiler warnings
- perf: add release profile — strip + LTO + codegen-units=1
- refactor: replace ureq with curl subprocess, drop rustls dependency
- v7.9.0: Code Health — file splits + milestone strip
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bc39 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bc39 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bc39 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bc39 Use this direct
- feat: improved TUI tree view — workgroup grouping, navigation, live status
- perf: TUI performance optimization — batch queries + throttled metrics
- release: v7.8.0 — Autonomous Experiment Loop + TUI Tree View
- feat: add experiment loop core + CLI wiring
- feat: add rolling context compression for workgroup prompts
- feat: add tree view mode to TUI (toggle with 't' key)
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-54ea Use this direct
- fix: get_completion_summary NULL handling + experiment status/persist wiring
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-ca3d Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-ca3d Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-ca3d Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-ca3d Use this direct
- release: v7.7.0 — Collective Intelligence
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-a6ea Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-a6ea Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-a6ea Use this direct
- release: v7.6.0 — Shared Context Threads
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-c886 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-c886 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-c886 Use this direct
- chore: remove dispatch batch TOMLs from repo, update gitignore
- release: v7.5.2 — stabilization (zero clippy warnings, SQL fix, 295 tests)
- feat: Fix ALL clippy warnings in the codebase. Run `cargo clippy -
- fix: include merged status in similar-tasks query, align batch test fields
- fix: robust judge parsing, diff truncation, committed-diff support
- release: v7.5.1 — memory quality + dispatch intelligence
- feat: surprise-filter, cross-session hints, best-of-n dispatch (v7.5 P1)
- release: v7.5.0 — routing intelligence (budget-aware routing + auto-judge)
- feat: auto-judge review + budget-aware cost-efficiency routing (v7.5)
- feat: budget-aware cost-efficiency routing for agent auto-selection
- release: v7.4.0 — episodic memory, success routing, code health
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-6c91 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-6c91 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-6c91 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-6085 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-6085 Use this direct
- fix: add --events flag to aid show (no-op, documents default behavior)
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-6085 Use this direct
- fix: run merge verify command through shell for redirect support
- release: v7.3.0 — code health, file splits, batch UX
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-2f03 Use this direct
- fix: accept both [[task]] and [[tasks]] in batch TOML files
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-2f03 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-2f03 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-2f03 Use this direct
- release: v7.2.2 — retry --dir override, fast-fail diagnostic hint
- release: v7.2.1 — fix streaming -o, remove OB1 agent
- fix: write output file for streaming agents (-o flag)
- release: v7.2.0 — model cascade, conditional batch chains
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-f652 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-f652 Use this direct
- release: v7.1.0 — empty diff guard, foreground timeout, zero warnings
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-78b3 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-78b3 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-78b3 Use this direct
- release: v7.0.1 — retry worktree reuse, exit_code in JSON output
- fix: retry reuses existing worktree, exit_code in --json output
- fix: rename task_hook_json to avoid duplicate definition after merge
- feat: v7.0 foundation — JSON output, result forwarding, workspace, trust tiers
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bd59 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bd59 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bd59 Use this direct
- feat: [Shared Workspace] Path: /tmp/aid-wg-wg-bd59 Use this direct
- release: v6.1.0 — teams as knowledge context, not agent restrictions
- feat: teams as knowledge context — soft preferences, not agent restrictions
- docs: update website for v6.0.0 — add Teams section, team command, version bump
- release: v6.0.1 — improved UX for in-place tasks
- fix: improve UX for in-place (no worktree) tasks
- feat: aid team — native team concept for role-based agent selection
- release: v5.9.2 — merge-group test + real-world merge validation
- chore: auto-commit agent changes before merge
- release: v5.9.1 — fix merge data-loss, comprehensive merge tests
- test: comprehensive merge tests — 17 new tests covering all data-loss scenarios
- fix: prevent data loss in aid merge — validate commits, auto-commit, proper cleanup
- chore: v5.9.0 — store v2 versioning, skill packages, graceful upgrade
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: [Shared Context: v59-features] Auto-created for batch dispat
- chore: bump version to 5.8.2
- fix: improve show --diff and merge UX for non-worktree tasks
- chore: v5.8.1 — update README, website docs for fast query & setup
- fix: setup differentiates first-time vs returning users
- fix: setup shows current config status when already configured
- fix: setup wizard UI polish — sections, key masking, verify spinner
- feat: setup detects all built-in agents + custom agents
- fix: setup wizard shows "Press Enter to skip" hint
- feat: aid setup — interactive configuration wizard
- fix: default free tier to openrouter/free
- feat: v5.8.0 — aid query (fast LLM via OpenRouter)
- feat: auto-publish to crates.io on tag push + install.sh
- fix: strip com.apple.provenance xattr in install command
- chore: v5.7.0 — broadcast bridge, false-positive fix, workspace setup
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: [Shared Context: v57-broadcast] Auto-created for batch dispa
- feat: [Shared Context: v57-broadcast] Auto-created for batch dispa
- docs: update README and website for v5.4-5.6 features
- docs: add project CLAUDE.md with install instructions
- chore: v5.6.1 — CLI arg ergonomics (group create optional context, summary positional group, run -g)
- fix: improve CLI arg ergonomics
- chore: v5.6.0 — shared findings for workgroup collaboration
- feat: [Shared Context: v56-findings] Auto-created for batch dispat
- feat: [Shared Context: v56-findings] Auto-created for batch dispat
- feat: [Shared Context: v56-findings] Auto-created for batch dispat
- feat: [Shared Context: v56-findings] Auto-created for batch dispat
- feat: [Shared Context: v56-findings] Auto-created for batch dispat
- feat: v5.5.0 — task tree visualization, workgroup summary
- feat: [Shared Context: v55-tree-summary] Auto-created for batch di
- feat: [Shared Context: v55-tree-summary] Auto-created for batch di
- feat: [Shared Context: v55-tree-summary] Auto-created for batch di
- chore: v5.4.2 — orchestrator-only memory, explicit --project flag
- feat: memory update command + age in prompt injection
- fix: memory list/search project-scoped by default, add --all flag
- fix: memory list/search auto-scopes to current project
- chore: v5.4.1 — bug fixes, task export, dogfood improvements
- fix: update auto-retry test for verify_status behavior change
- fix: revert unnecessary load_metrics expansion to completed tasks
- fix: TUI Progress column shows milestones for completed tasks
- feat: [Shared Context: v54-fixes-and-export] Auto-created for batc
- fix: verify failure should not override task status to Failed
- feat: [Shared Context: v54-fixes-and-export] Auto-created for batc
- feat: [Shared Context: v54-fixes-and-export] Auto-created for batc
- chore: v5.4.0 — agent memory system, verify status
- feat: add VerifyStatus to distinguish execution failure from verify failure
- fix: align memory CLI with canonical Memory struct
- feat: add aid memory CLI commands
- feat: add memory injection to prompt pipeline
- feat: [Shared Context: v54-memory] Auto-created for batch dispatch
- feat: [Shared Context: v54-memory] Auto-created for batch dispatch
- feat: [Shared Context: v54-memory] Auto-created for batch dispatch
- feat: [Shared Context: v54-memory] Auto-created for batch dispatch
- feat: add agent store website at store.agent-tools.org
- chore: v5.3.1 — migrate agent store to agent-tools-org, add script support
- chore: migrate repo to agent-tools-org organization
- docs: update README and website for v5.2-5.3 features
- chore: v5.3.0 — hooks, prompt compaction, UTF-8 safety
- fix: UTF-8 safe truncation + hooks test constructors
- fix: align indentation in main.rs hooks wiring
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: [Shared Context: v53-hooks-compaction] Auto-created for batc
- chore: v5.2.0 — agent analytics, agent fork, test deadlock fix
- feat: [Shared Context: v52-features] Auto-created for batch dispat
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: [Shared Context: v52-features] Auto-created for batch dispat
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: [Shared Context: v51-release] Auto-created for batch dispatc
- chore: bump version to 5.1.0
- feat: [Shared Context: v51-store-wave2] Auto-created for batch dis
- fix: custom agent display name + background worker + retry resolution
- feat: add aid store subcommand (browse, install, show)
- fix: use correct custom agent TOML fields (id + display_name)
- fix: escape AID_TASK_ID in custom agent example to fix tsc
- feat: IMPORTANT: When editing text/config files, make targeted ed
- chore: bump version to 5.0.1
- fix: v5.0.1 — custom agent dogfood fixes + contention prevention
- feat: [Shared Context: v50-contention] Auto-created for batch disp
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: [Shared Context: v50-dogfood] Auto-created for batch dispatc
- feat: [Shared Context: v50-dogfood] Auto-created for batch dispatc
- feat: [Shared Context: v50-dogfood] Auto-created for batch dispatc
- feat: v5.0 — custom agent definitions, agent CLI, worktree base branch fix
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: [Shared Context: v50-wave1] Auto-created for batch dispatch
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: add agent-optimized website at aid.agent-tools.org
- feat: v4.8 — stabilization: codebuff cost, worktree escape, TUI dim
- feat: [Shared Context: v48-bugs] Auto-created for batch dispatch
- feat: IMPORTANT: When editing text/config files, make targeted ed
- docs: update README for v4.7 — codebuff setup guide, cost warning, pricing update
- feat: v4.7 — self-evaluation fixes, pricing update, codebuff cost tracking
- chore: bump version to v4.7.0
- feat: v4.6 — cost tracking overhaul, agent-aware cost labels
- feat: [Context] [Context Files - read these before starting] - src
- fix: upgrade codebuff SDK to v0.10 — local agent execution, no WebSocket
- feat: v4.5 — codebuff plugin, TUI stats view, retry worktree fix
- feat: [Context] [Context Files - read these before starting] - src
- feat: v4.4 — intelligent task routing with classifier + capability matrix
- fix: word-boundary matching for classifier, poison-safe AidHomeGuard
- feat: [Context] [Context Files - read these before starting] - src
- chore: bump version to v4.3.0
- feat: v4.3 — ob1 coding support, cursor budget model, startup zombie cleanup
- feat: [Shared Context: v43-fixes] Auto-created for batch dispatch
- docs: update README for v4.2 — ob1 agent, worktree CLI, workspace isolation
- chore: add ob1 to available agents list in error message
- feat: add ob1 agent adapter — multi-model coding CLI
- fix: worktree list handles macOS /private/tmp symlink
- feat: add `aid worktree create/list/remove` CLI commands
- feat: worktree escape detection — warn if agent modified main repo
- fix: watch --group scope leak, auto cherry-pick on merge
- chore: bump version to v4.1.0
- refactor: split TUI modules — app.rs and ui.rs under 300-line limit
- feat: workspace isolation — AID_GROUP env var, auto-cleanup, merge precheck
- feat: upgrade agent capabilities — cursor/gemini coding support, fallback chain
- chore: bump version to v4.0.1
- feat: progress reporting in quiet watch + board poll detection
- fix: TUI color palette — fix invisible selected text, improve contrast
- docs: update README for v4.0 — clean, merge --group, CLI hints
- chore: bump version to v4.0.0
- feat: aid merge --group for bulk merging workgroup tasks
- feat: watch hints after background dispatch and batch
- feat: contextual CLI hints and after_help examples
- feat: IMPORTANT: When editing text/config files, make targeted ed
- chore: bump version to v3.9.0
- fix: auto-retry after verify failures
- feat: TUI detail view tab system — events/prompt/output
- feat: [Shared Context: v39-wave2] Auto-created for batch dispatch
- feat: [Shared Context: v39-wave2] Auto-created for batch dispatch
- feat(batch): support defaults section
- feat: [Shared Context: v39-wave1] Auto-created for batch dispatch
- docs: update README for v3.8 — stream board, batch fields, kilo agent
- chore: bump version to v3.8.0
- feat: v3.8 — modular architecture, stream board, TUI polish
- feat: batch read_only/budget fields, auto-budget detection, TUI duration fix
- chore: bump version to v3.7.0
- feat: v3.7 — rate-limit auto-expiry, batch pre-check, worktree lock fix
- feat: [Shared Context: v37-tasks] Auto-created for batch dispatch
- feat: [Shared Context: v37-tasks] Auto-created for batch dispatch
- feat: [Shared Context: v37-tasks] Auto-created for batch dispatch
- chore: bump version to v3.6.0
- feat: clear-limit CLI, codex model passthrough, gpt-5.4 registry
- chore: bump version to v3.5.1
- feat: TUI multipane v2 — scrolling, rich headers, all tasks, Enter/Esc navigation
- chore: bump version to v3.5.0
- feat: enrich TUI multipane with duration, tokens, cost, model, milestone, metrics
- feat: batch verify=true support, rate-limit precheck, diff exclude locks, CLI help
- chore: bump version to v3.4.0
- feat: model-level history stats, budget model auto-selection, improved CLI help
- feat: [Shared Context: v34-wave1] Auto-created for batch dispatch
- feat: [Shared Context: v34-wave1] Auto-created for batch dispatch
- feat: [Shared Context: v34-wave1] Auto-created for batch dispatch
- chore: bump version to v3.3.0
- feat: multi-task watch support and indent fix
- enhance rate-limit tracking to store recovery time and display in config
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: IMPORTANT: When editing text/config files, make targeted ed
- chore: bump version to v3.2.0
- fix: align multipane bridge with structured PaneData events
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: IMPORTANT: When editing text/config files, make targeted ed
- chore: bump version to v3.1.0
- feat: add --exit-on-await flag for manager notification
- fix: add Kilo to agent usage stats iteration
- feat: add history-based agent scoring for auto-selection
- feat: IMPORTANT: When editing text/config files, make targeted ed
- feat: IMPORTANT: When editing text/config files, make targeted ed
- chore: bump version to v3.0.0
- docs: add kilo to agent help text
- feat: IMPORTANT: When editing text/config files, make targeted ed
- fix: disable prompt detection for streaming agents
- chore: remove batch dispatch files
- chore: bump version to v2.9.0
- feat: add OpenCode --session retry for session continuity
- fix: add missing agent_session_id to test Task structs
- feat: pass context files to OpenCode via -f flag
- feat: IMPORTANT: When editing text/config files, make targeted ed
- chore: rename crate to ai-dispatch for crates.io publish
- chore: bump version to v2.8.0
- feat(retry): add --agent flag to override agent for retries
- feat: [Shared Context: v28-resilience] Auto-created for batch disp
- feat: add text-edit prompt guard for non-code files
- feat: sync Cargo.lock toworktrees to avoid redundant dependency resolution
- feat: validate fallback agent in batch file parser
- chore: bump version to v2.7.0
- feat: [Shared Context: v27-native-flags] Auto-created for batch di
- feat(gemini): upgrade to streaming mode with native CLI flags
- feat: [Shared Context: v27-native-flags] Auto-created for batch di
- feat: use native CLI flags for read-only and full-auto modes
- feat: [Shared Context: v27-native-flags] Auto-created for batch di
- chore: bump version to v2.6.0
- feat: [Shared Context: v26-efficiency-opencode] Auto-created for b
- feat: add auto rate-limit detection for codex
- chore: bump version to v2.5.0
- feat: [Shared Context: v25-polish] Auto-created for batch dispatch
- feat: [Shared Context: v25-polish] Auto-created for batch dispatch
- fix: parse OpenCode JSON token events
- fix(cursor): parse stream-json token usage
- feat: [Shared Context: v25-polish] Auto-created for batch dispatch
- feat: add --fallback agent and fix codex worktree trust
- feat: add `aid init` command with default skills
- chore: prepare for open source release
- chore: bump version to v2.2.0
- feat: [Shared Context: v22-budget] Auto-created for batch dispatch
- feat: add budget-aware agent selection
- feat: [Shared Context: v22-budget] Auto-created for batch dispatch
- fix(show): fall back to default log output
- chore: bump version to v2.1.0
- fix(board): show awaiting prompt instead of output context
- feat: add completion notification feed
- feat(respond): accept stdin and file input
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- fix(batch): persist skipped dependency tasks
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- feat: add show context prompt inspection
- feat(batch): limit concurrent batch dispatches
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- docs: update README for v2.0.0 and add Claude Code prompt file
- feat(cli): add merge command for completed tasks
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- feat: [Shared Context: v21-robustness] Auto-created for batch disp
- chore: bump version to v2.0.0
- feat: add multi-repo task dispatch
- feat(templates): add prompt template support
- feat: [Shared Context: v20-capabilities] Auto-created for batch di
- feat: [Shared Context: v20-capabilities] Auto-created for batch di
- feat: add task completion webhooks
- feat: add benchmark command for multi-agent comparisons
- docs: update README for v1.7.0 features
- chore: bump version to v1.7.0
- fix: inherit retry worktree base
- feat: show retry chain history
- feat: make task max duration configurable
- feat(usage): add per-agent execution stats
- feat: [Shared Context: v17-ux] Auto-created for batch dispatch
- feat: [Shared Context: v17-ux] Auto-created for batch dispatch
- feat: [Shared Context: v17-ux] Auto-created for batch dispatch
- chore: bump version to v1.6.0
- refactor(show): extract explain module
- refactor(cmd): extract retry logic from run
- feat: [Shared Context: v16-quality] Auto-created for batch dispatc
- feat: [Shared Context: v16-quality] Auto-created for batch dispatc
- feat: [Shared Context: v16-quality] Auto-created for batch dispatc
- docs: update README for v1.5.0 features
- chore: bump version to v1.5.0
- feat: [Shared Context: v15-fixes] Auto-created for batch dispatch
- feat: [Shared Context: v15-fixes] Auto-created for batch dispatch
- feat: [Shared Context: v15-fixes] Auto-created for batch dispatch
- feat: dependency-based DAG scheduling and v1.4.0 release
- feat: add agent capability profiles and pricing table
- feat: [Shared Context: v14-features] Auto-created for batch dispat
- feat: [Shared Context: v14-features] Auto-created for batch dispat
- feat: [Shared Context: v14-features] Auto-created for batch dispat
- feat: [Shared Context: v14-features] Auto-created for batch dispat
- feat: [Shared Context: v14-features] Auto-created for batch dispat
- chore: release aid v1.3.0
- fix: detect zombie/defunct processes in zombie task cleanup
- feat: add skills parameter to aid_run MCP tool
- feat: enforce post-task worktree commits
- feat(tui): add dashboard view
- feat(run): auto-apply default skills
- chore: release aid v1.2.0
- fix: revert unintended README changes from interactive-io task
- feat: add PTY input forwarding for background tasks
- docs: rewrite ai-dispatch readme
- feat: share workgroup milestone findings
- chore: release aid v1.1.1 — milestone reporting
- feat: surface task milestones in dashboards
- chore: release aid v1.1.0
- feat: add skill injection for methodology-guided agent dispatch
- feat: add MCP server mode for native Claude Code tool calls
- feat: add smart agent auto-selection
- feat: add process metrics to tui dashboard
- feat: consolidate CLI from 17 to 11 commands for v1.0
- feat: fix 4 reliability bugs for v1.0
- chore: fix clippy warnings and bump to v0.9.0
- feat: add task dependency DAG to batch dispatch
- feat: add `aid explain` — AI-assisted task log explanation
- feat: scope tui watch by task and workgroup
- chore: release aid v0.8.0
- feat: add workgroup lifecycle commands
- chore: release aid v0.7.0
- feat: extend workgroup task views
- feat: add workgroup shared context
- chore: release aid v0.6.0
- feat: improve streaming usage tracking
- feat: add wait commands for task orchestration
- feat: release aid v0.5.0
- feat: v0.5 Phase 0 — command stubs, store migration, audit/review extraction
- chore: v0.5 foundation — add deps, Serialize derives, parent_task_id
- feat: v0.4 verify + context + review (agent collaboration)
- feat: v0.3 worktree isolation, batch dispatch, cursor adapter
- feat: v0.2 observability — cost tracking, OpenCode adapter, stderr capture, richer events
- feat: implement aid MVP v0.1 — multi-AI CLI team orchestrator
- Initial commit: add DESIGN.md
