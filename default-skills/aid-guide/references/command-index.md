# Public Command Index

`aid capabilities --json` discovers `aid.execution/1` without opening the task store.
`aid run <agent> <prompt> --policy caller-owned --id <ID> --model <MODEL> --json`
submits exactly one execution. `aid wait <ID> --json [--timeout SECS]` and
`aid stop <ID> --json [--force]` print settlement receipts; `aid show <ID> --json`
embeds the receipt as `execution`. See [caller-owned execution](caller-owned.md) for admission and exit codes.

Use this index to select a command. Run `aid <command> --help` for its complete
current arguments.

For [compact task views](task-operations.md#compact-views), use `aid show <ID> --summary --brief`,
`--json --brief` for status fields alone, or `--output --focus` with `tests`, `locations` or `failures`.

## Dispatch and execution

| Command | Purpose |
|---|---|
| `aid capabilities` | Read-only `aid.execution/1` capability discovery with `--json`; caller-owned refused flags include `dry_run`, `container`, `on_done` and `hook`. Agent aliases/case normalize for same-ID submission; unknown served-model lists retain the explicit model. |
| `aid run` | The `gemini` agent name is removed; use `agy`, a Google provider through `opencode`/`kilo`, or a custom agent. Bare `--judge` defaults to `agy`. Stale removed-agent tables in `agent_config.toml` are ignored with one warning per file/key per process; explicit removed-agent requests still fail. Codex carries only selected provider configuration across exec, app-server, and fallback; inline credentials refuse launch, and custom providers retain Codex route accounting (see [configuration.md](configuration.md)). `--read-only` compares the entire Git repository plus HEAD and its current branch; unrelated ref updates are diagnostics. Provenance is private to read-only tasks and absent from task events; ordinary tasks write none. Recorded restrictive native launch provenance turns checkout differences into an input-instability warning with baseline/current HEAD and changed paths, preserving the agent result; missing/unknown proof and snapshot failures still fail closed. Native Codex grants writes only to one staging directory and publishes reports and outputs through validated descriptors. Automatic host audit reports use the task directory; violations preserve evidence, skip verification without another failure, and retain audit post-processing; omitted `--dir` uses cwd, and non-Git directories warn that enforcement is unavailable. `--remote-build [BOX]` runs Cargo builds on rbox (bare/auto picks once; retry reuses box, rbox-routed verify re-picks once only for saved auto-picked boxes with confirmed pre-command infrastructure failure; sync failures and possibly running jobs are not replayed). `aid show` preserves infrastructure diagnostic lines without truncation. Remote verification consumes the remaining saved task duration bounded by its hard cap across attempts; expiry records `timed_out` without launching a command. Local/no-remote verification retains 120 seconds; see [dispatch.md](dispatch.md). `--backup TARGET[:FOLDER]` / `--no-backup` override the project's `[backup]` artifact upload (`gdrive` via `gws`); `aid retry` inherits the setting. Dispatch one agent task with optional worktree, verification, retry, audit, context, skills, or background execution; only a successful `TaskOutcome` exits 0 in the foreground. A Degraded route prints a warning at dispatch and is not diverted; family-metered warnings use only the resolved model’s pool, and budget mode retains quota-continuation pins. Decoded provider capacity errors fail the task with the error and model and hold that model briefly. Capacity creates no automatic continuation or waiting child; recovery uses the ordinary `--retry` budget or manual `aid retry`, with no automatic agent substitution. Explicit `--cascade` retains its configured policy; see [dispatch.md](dispatch.md) for merged PTY provenance. Automatic cascades retain the first launchable advice peer and its model, excluding the exhausted agent and always Claude; an empty launchable set never uses an advisory rescue. Explicit cascade lists retain order and custom names. For `aid run --best-of N`, race ranked launchable builtin advice candidates with their resolved models, cycling when fewer than N can launch; no launchable candidates is an error. |
| `aid advise` | Preview declared-profile agent/model routing without dispatching or writing task state. Candidates include `capability_evidence` (`canonical_id`, raw `scores`, `selected`, nullable 0–10 `capability`, `harness`); every score preserves source/board/cli/effort/value/unit/rank/of/CI/date. The report adds `sources` (ok/count/updated_at/licence/attribution/url/error). Agentic categories (including simple-edit) use exact CLI+model+configured-effort Terminal-Bench 4.0 accuracy, else Epoch ECI with `harness unmeasured`; frontend uses LMArena webdev (configured effort when available, otherwise highest raw value); research/documentation use ECI. Rescale is `10*(value-min)/(max-min)` within that source/board/unit; accuracy uses 0–100 percent or 0–1 rate, ECI/webdev use model-level snapshot min/max, including effort-tagged webdev rows. Missing/degenerate data is unknown. `breakdown.complexity_bonus` was removed. JSON candidates include an additive `quota` object (status incl. `unknown` without evidence, wall, used percent, freshness), `auth` (`failed` with `observed_at`, or `unknown`), `exclusion_codes`, `demotion_reason`, and `breakdown.headroom_penalty`; candidates also expose optional `billing` evidence and a separate `breakdown.billing` term. Configured API routes have independent monthly USD billing and a `breakdown.pace` term. Needs-human refusal markers, observed auth failures, and billing-excluded routes are never recommended; ordinary quota holds may remain advisory but cannot launch automatically; the report adds `caller`. Quota terms use the resolved model’s metered group. Per-model-family agents expand to one explicitly pinned candidate per served family, using the served-model cache before the catalog; run the recommendation with the agent and `--model <pinned>`. Run hints use this ranker with declared profile defaults; Claude is recommended only with team preference; an explicit run agent selects execution without changing the advice profile. When agy is installed and enabled, Gemini is ineligible with `superseded_by_agy` and never recommended. Not-installed candidates are ineligible and never recommended; `recommended` is null when no installed, enabled route outside superseded and weaker-caller-pool exclusions is permitted. `--caller-model <model>` (else `AID_CALLER_MODEL`) excludes weaker models on the caller's provider pool. Each candidate and the recommendation carry `model`, `pinned`, and `source` from the resolver `aid run` uses (`explicit` / `forced_default` / `sticky` / `custom_forced` / `smart_route` / `budget_route` / `cli_config` / `agent_default`); `model: null` prints as `agent default (unknown)`. `unrated_served_models` lists served, unrated models newer than the candidate's model (omitted when empty). |
| `aid batch` | Dispatch a dependency-aware TOML task graph. Batch retry reports caller-owned refusals per task and continues the group. Automatic fallback retains advice models and declared profiles; retries use saved dispatch arguments before legacy category/profile fields. `aid batch retry` retries failed members and resumes the latest recorded session on same-agent retries when supported. |
| `aid benchmark` | Run the same task through multiple agents and compare results. |
| `aid ask` | Defaults to `agy`. Run a focused research or exploration request with optional files. |
| `aid query` | Query an LLM directly, optionally using automatic routing. |
| `aid classify` | Ask TypeSafe Jev typed `noul`/`choice`/`score` questions about a text or JSON state (stdin by default); also the single-item MCP `classify` tool. `--batch <items.jsonl> --out <results.jsonl> [--jobs N] [--resume]` appends per-item results with shared backoff, 4 workers by default (1-16), resume by successful id, and stderr totals/choice counts. Exits 2 no key, 3 API error, 4 invalid setup/questions, 5 single-state refusal, 6 batch item failures. Answers over agent output are hints, never a verdict; see [classify.md](classify.md). |
| `aid build` | Run supported Cargo checks (check/clippy) with compact diagnostics; zero-unit no-target runs fail clearly. |
| `aid test` | Run Cargo tests with trusted guarantees: zero-match filters fail, executed tests are named, failures stay compact. |
| `aid experiment` | Run and inspect metric-driven iterative experiments. |

## Observe and control tasks

| Command | Purpose |
|---|---|
| `aid errors` | Inspect recent CLI parse errors and pre-task rejections, with correction hints; see [command-errors.md](command-errors.md). |
| `aid board` | Show the current task board (default: current project only; `--all` shows every project). Includes verification tags when verification has something to report. |
| `aid watch` | Follow live task or group progress in text mode, the TUI, or a JSONL stream. |
| `aid wait` | JSON wait/stop require a caller-owned task (default tasks: exit 3, `policy_unsupported`). JSON waits keep `unconfirmed` open until timeout; settlement derives from the worker barrier and recorded agent process group. Block until selected tasks or a group finish worker settlement, including delivery and verification checks; returns non-zero when any task did not succeed. |
| `aid show` | JSON embeds the last persisted execution receipt without process observation; normal startup migrations and reaping still run. `--explain` defaults to `agy`; historical agent names remain readable. `--log` includes per-task `worker.log` stderr/panic diagnostics (`--full` for all lines). Inspect task state, outcome, verification, events, context, output, result, transcript, summary, audit, or diff; prints `Backup: <url>` (also `backup_url` in `--json`) once an artifact backup was uploaded; `--start-commit` follows every `parent_task_id` link to the root of the chain, including tasks dispatched with `--parent`, and prints the root's recorded start as one full resolved commit id and newline, independent of HEAD and the patch base. There is no retry marker; missing ancestors, a missing root start, or a root start this repository cannot resolve are errors. It conflicts with `--patch` and the same modes and modifiers. `--patch` emits only raw patch bytes for the whole task checkout, including retry history and committed, staged, unstaged and untracked files. Bases fold recorded starts through common ancestors so merges cannot erase delivery. Only untracked `.aic/audits/` reports are excluded; an unrepresentable untracked directory is an error. For an in-place task it also includes anything else changed in that checkout since the task started. `--diff --branch` widens the diff from the task's own commits to the whole branch. Failed runs with provider-attributed excerpts outside fixed provider rules record milestone event metadata `unclassified_failure: true` with a capped `provider_excerpt`, preserving the original error reason; unsplit PTY quota excerpts cannot fail exit-zero runs or establish long/manual holds. |
| `aid tree` | Show task ancestry and retries, including quota continuations from already-failed runs with agent-scoped transient PTY excerpts. |
| `aid respond` | Supply an answer to a task awaiting input; aid writes it to the PTY and consumption stays unconfirmed. Codex refuses `respond`; use `reply` or `steer` on app-server tasks. |
| `aid reply` | Send a message to a running task and optionally wait until it is written to the PTY; consumption stays unconfirmed. Background and foreground Claude streaming workers confirm acceptance only after a matching UUID replay; `--async` confirms queuing. Failed or timed-out Claude steer writes remain unconfirmed without failing the task. Initial prompt writes use the task deadline and fail on write errors except broken pipe. Legacy Claude workers refuse input. Codex app-server confirms acceptance with a turn ID; exec fallback refuses input. |
| `aid steer` | Inject updated direction into a running task; successful forwarding means written to the PTY, consumption unconfirmed. Codex app-server waits for acceptance with a turn ID; exec fallback refuses input. Claude streaming workers wait for a matching UUID replay (`accepted by claude`); writes alone remain unconfirmed and are never automatically resent. Legacy Claude workers refuse input. |
| `aid unstick` | Queue a recovery nudge or request escalation. PTY writes leave consumption unconfirmed. |
| `aid stop` | Default text mode rejects terminal rows before touching their workers; caller-owned text and JSON stops can target terminal rows. JSON refuses default tasks with exit 3 (`policy_unsupported`). Stop one task or its retry tree; Codex app-server receives turn interruption first. `--force` kills verified processes immediately. Reused PIDs are never signalled; unverifiable live identities fail without settlement. A terminal row with no live task process keeps artifacts and locks untouched: text retains its terminal error, while `--json` acknowledges settlement. Caller-owned exit checks do not reap recorded processes; see [dispatch.md](dispatch.md). |
| `aid retry` | Start a new attempt using prior task context and artifacts; supersedes a non-terminal task by stopping its live worker first. Optional `--model`, `--idle-timeout`, and `--feedback-file` (`-F`) override those fields; unspecified model/idle-timeout inherit the original task. Same-agent retries resume the latest recorded session when supported; switching agents clears it. |
| `aid merge` | Merge delivered code only when its outcome is successful by default; `--force` overrides a failed or inconclusive verification and records the reason. This is not principal acceptance. |

## Review and artifact custody

| Command | Purpose |
|---|---|
| `aid accept` | Record the principal's explicit acceptance of a terminal task artifact. |
| `aid reject` | Record rejection while preserving every artifact. |
| `aid gc` | Collect an accepted task; worktree deletion requires recursive durability proof. Tasks without worktrees reclaim only eligible fallback Cargo targets. |
| `aid worktree` | Create or list AID-managed worktrees; it does not destroy them. |

## Organize knowledge and collaboration

| Command | Purpose |
|---|---|
| `aid group` | Create and manage workgroups; `summary <group-id>`, `finding add/list/get/update <group-id>`, and `broadcast <group-id> <message>` handle shared results and publish messages to a file; member consumption is unconfirmed. |
| `aid team` | Manage reusable team definitions. |
| `aid memory` | Add, search, update, version, or forget project memory. |
| `aid kg` | Add, query, invalidate, search, or inspect temporal knowledge-graph facts. |
| `aid notifications` | Print recent task notifications. |
| `aid export` | Export a task in a supported format. |

## Configure and administer

| Command | Purpose |
|---|---|
| `aid setup` | Configure AID, optionally set/replace the TypeSafe (Jev) macOS keychain key with hidden terminal input and classify verification (`OK` or `FAILED: <message>`), and install bundled resources when needed. |
| `aid project` | Initialize, inspect, or synchronize project configuration. |
| `aid agent failures` | List diagnostic-allowlisted unclassified failure markers, newest first; grouping uses byte-identical raw excerpts. Filters: `--agent <name>`, `--since <duration>` (default `7d`), `--limit N` (default `50`, before grouping). `--json` emits full grouped records, or `[]` for no matches (the classify pipe refuses `state is empty`). Malformed rows are skipped and counted on stderr. This command dispatches no agent and changes no state. For optional advisory hints, pipe JSON to the tool-free `aid classify` API command (example in command-errors.md); answers change no holds, markers, or rules. |
| `aid agent` | Register custom agents with `add <name>` and inspect built-in agent availability and related state. `aid agent config <name> --model` sets a sticky default for `aid run` and `aid batch`. `aid agent quota --json` emits an array of agent `{id, kind, status, detail}` rows and API-route `{id, kind, month, spend_usd, budget_usd, unpriced_tasks, state, pace_penalty, resets_at}` rows (schema in configuration.md), without credential identifiers. `aid agent quota` shows live used percent and freshness when an aidbar snapshot exists; `STALE` is display-only. `aid agent list` includes `claude` and configured API routes. API-route quota rows show IN PLAN / OVERAGE / EXHAUSTED and UTC completion-month USD spend against budget, with feed-priced token estimates for unreported costs and a visible unpriced-task count. Stop budgets are checked at launch; concurrent or long tasks can finish above budget. API routes reject `--container`. API routes use Claude Code `apiKeyHelper` settings with validated keychain identifiers; aid never reads the key and removes `ANTHROPIC_API_KEY` only from route launches. `aid agent list --json` quota objects carry `ok` (a successful probe observed it), `unknown` (no evidence), `degraded`, `partial`, or `limited` state plus `used_percent`, `resets_at`, and `source` (`probe` / `marker` / `none`); each agent carries `auth` (`failed` with `observed_at` after a not-signed-in run within the last hour; OpenCode structured 401 auth holds last until credential/config file metadata changes or an explicit successful run, else `unknown`). Its `models` object carries `default_source` (`sticky` / `custom_forced` / `budget_route` / `cli_config`; `null` with `default` when unknown), and each `models.available` row carries `rated` and `source` (`catalog` / `served` / `pricing_override`); each row adds `capability_evidence` with canonical ID, raw scores (source/board/cli/effort/value/unit/rank/of/CI/date), selected score, nullable capability and harness label. `capability`/`rated` use the complex-impl leaderboard rule, including served-only models; unknown capability is `null` and unrated. The response adds `sources` with ok/count/updated_at/licence/attribution/url/error; `input_per_m`/`output_per_m` are the price cost estimation resolves, `null` when unknown. `aid agent quota` prints `UNKNOWN` for a route no probe observed, and `OVERAGE` (with reported credits balance) or `EXHAUSTED` instead of `OK` when fresh billing evidence reports those states. A NeedsHuman hold on `aid agent list` prints `needs human: <stored first line> — fix, then aid config clear-limit <agent>` rather than a bare `LIMITED`. |
| `aid config` | Inspect agents, pricing, installed skills, templates, and prompt budgets. `aid config clear-limit codex-provider:<id>` clears one Codex custom provider hold; `all` also clears discovered provider markers. Pricing overrides replace listed rows' tier and description; displayed prices come from the cost resolver. |
| `aid store` | Browse, install, inspect, and update community packages. |
| `aid tool` | Manage reusable tool definitions. |
| `aid credential` | Manage credential-pool entries. |
| `aid byok` | Manage custom OpenAI-compatible providers through opencode. |
| `aid container` | Container home mounts retain `.gemini` for agy authentication and mount `.qwen` for Qwen authentication. Build, list, or stop development containers. |
| `aid hook` | Install or invoke supported AID hooks; task hook payloads expose additive `outcome` and `verify_status` fields. `session-start` also lists settled tasks the session dispatched and has not read with `aid show`/`aid wait`. |
| `aid mcp` | Start AID's stdio MCP server; task payloads expose additive `outcome` and `verify_status` fields. The `classify` tool takes `state`, `state_json`, `questions`, and `model` and returns the same JSON as `aid classify`. |
| `aid doctor` | Report repository/worktree hygiene, leaked operator symlinks, and NeedsHuman agent holds; `--apply` repairs only those symlinks without bypassing custody. |
| `aid clean` | Trim historical output copies after `--older-than` days (default 7); `--dry-run` reports rows and bytes; `--vacuum` explicitly compacts an idle database with sufficient temporary free space. Remove disposable logs and caches while retaining custody evidence; reclaims a task's fallback cargo target only once the directory it was keyed from is gone, and reports how many it held back. |
| `aid web` | Serve the embedded dashboard and client API; `--port` selects the listening port (default 8080), `--host` selects the bind address and non-loopback binds require `--token`. |
| `aid upgrade` | Upgrade AID after checking active-task safety. |
| `aid changelog` | Read release notes. |

## Reporting

| Command | Purpose |
|---|---|
| `aid usage` | Report token and usage totals grouped by agent or API-route ID, plus per-agent overage task counts and estimated costs from dispatch-time billing events. JSON adds `overage` rows with known estimated cost and unknown-cost task counts. |
| `aid cost` | Report estimated costs by group, agent, or period. |
| `aid stats` | Report outcome-based task success, declared difficulty versus outcomes, models, failures, and usage concentration. |

## Subcommand index

| Family | Commands |
|---|---|
| Batch | `aid batch init`, `aid batch retry` |
| Agents | `aid agent show`, `aid agent config`, `aid agent add`, `aid agent remove`, `aid agent fork` |
| Hooks | `aid hook session-start` |
| Configuration | `aid config agents`, `aid config clear-limit`, `aid config pricing`, `aid config skills`, `aid config prompt-budget`, `aid config templates` |
| Workgroups | `aid group create`, `aid group list`, `aid group show`, `aid group update`, `aid group delete`, `aid group cancel`, `aid group summary`, `aid group finding`, `aid group finding add`, `aid group finding list`, `aid group finding get`, `aid group finding update`, `aid group broadcast` |
| Containers | `aid container build`, `aid container list`, `aid container stop` |
| Worktrees | `aid worktree create`, `aid worktree list` |
| Store | `aid store browse`, `aid store install`, `aid store show`, `aid store update` |
| Teams | `aid team list`, `aid team show`, `aid team create`, `aid team delete` |
| Tools | `aid tool list`, `aid tool show`, `aid tool add`, `aid tool remove`, `aid tool test` |
| Providers | `aid byok apply`, `aid byok remove`, `aid byok probe`, `aid byok example`, `aid byok doc` |
| Credentials | `aid credential list`, `aid credential add`, `aid credential remove` |
| Projects | `aid project init`, `aid project show`, `aid project sync` |
| Memory | `aid memory add`, `aid memory list`, `aid memory search`, `aid memory update`, `aid memory forget`, `aid memory history` |
| Knowledge graph | `aid kg add`, `aid kg query`, `aid kg invalidate`, `aid kg timeline`, `aid kg search`, `aid kg stats` |
| Experiments | `aid experiment run`, `aid experiment status` |

MCP tools: `aid_run`, `aid_board`, `aid_show`, `aid_retry`, `aid_usage`,
`aid_get_findings`, `aid_ask`, `aid_agents`, `aid_advise`, and `classify`.

Global options include `--quiet`, `--help`, and `--version`. Quiet mode only
reduces informational output; use `aid wait` for blocking completion checks.

Prepaid preference: advice applies a fixed `breakdown.metering` penalty of −20
on pay-per-use routes (`spend_budget` or `none`) when another installed,
non-excluded subscription, account-pool, or per-model-family candidate (including
agy’s Google One subscription pools) is usable. Native Claude
with unknown quota also counts as prepaid. Degraded, limited, and held routes
never trigger this term. With no usable prepaid candidate, the term is zero.
A resolved model with known zero input and output prices is exempt from both
this penalty and the explicit-run notice. Nonzero and unknown prices remain
metered, including own-key (`none`) routes.
`metering_reason` names the prepaid routes; text advice shows the term and reason.
Explicit `aid run <metered-route>` remains allowed and prints one notice naming
usable prepaid routes with their used percentages (or `usage unknown`).
