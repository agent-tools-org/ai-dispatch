# Setup and Configuration

## First-time setup

```bash
aid setup
aid config agents
aid project init
aid project show
```

`aid setup` creates user configuration and installs bundled resources when the
skills directory is absent or empty. `aid init` is an internal compatibility
entry that can reinstall defaults and always refreshes the official guide.

The **TypeSafe (Jev)** step checks whether the login keychain contains
`typesafe-api-key` for account `$USER`, without reading or displaying the key.
At `Set/replace TypeSafe key? [y/N]`, Enter skips. On macOS, yes opens
`/usr/bin/security` with inherited terminal I/O for hidden key entry; the setup
step never captures the key or puts it in arguments, environment, files, or logs.
After storing, one tiny request through the existing `aid classify` path checks
the key and prints only `OK` or `FAILED: <message>` using the classifier's
key-free error message (including HTTP status). Without a TTY, setup does not
spawn the store command; run this yourself in a real terminal:

```bash
security add-generic-password -a "$USER" -s typesafe-api-key -U -w
```

TypeSafe keys are keychain-only on macOS; other platforms skip this step.

## Claude API account routes

Define one `[[api_route]]` per API account in `~/.aid/config.toml`:

```toml
[[api_route]]
id = "claude-api-ming"
agent = "claude"
keychain_service = "aid-anthropic-api"
keychain_account = "account-ming"
monthly_budget_usd = 200
over_budget = "stop"

[[api_route]]
id = "claude-api-meet"
agent = "claude"
keychain_service = "aid-anthropic-api"
keychain_account = "account-meet"
monthly_budget_usd = 200
```

Only `agent = "claude"` is supported. IDs must be unique, must not name a built-in,
and use letters, digits or hyphens. Budgets must be positive finite USD amounts.
`keychain_account` defaults to the route ID; `over_budget` defaults to `"stop"`.
Both `keychain_service` and the effective `keychain_account` must be non-empty and
contain only `[A-Za-z0-9._-]+`. Shell syntax, whitespace and newlines are rejected
when loading configuration.
Use `"bill"` to allow overage after the budget. Store the API keys as generic
passwords in the macOS login keychain under the specified service and account;
never put key values in TOML, prompts or dispatch environment arguments.

A route can use an `ant auth login` OAuth profile instead of a keychain item:

```toml
[[api_route]]
id = "claude-api-oauth"
agent = "claude"
ant_profile = "default"
monthly_budget_usd = 200
```

Set exactly one of `keychain_service` or `ant_profile`; `keychain_account` is
rejected without `keychain_service`. `ant_profile` must match `[A-Za-z0-9._-]+`
and must not start with `-` or `.`. At launch aid resolves `ant` to an absolute path
on `PATH` and checks that `configs/<profile>.json` exists in the ant config
directory (`$ANTHROPIC_CONFIG_DIR`, else `~/.config/anthropic` under the operator
home from `HOME` or passwd). It does not read the token. Only absolute `PATH`
entries are searched; `ANTHROPIC_CONFIG_DIR` must be absolute; launch is refused
when either path contains a `'`, carriage return or newline. The helper is `ANTHROPIC_CONFIG_DIR='<dir>' '<ant>' auth print-credentials
--access-token --profile <profile>`. The directory is pinned because tasks run with an
isolated HOME. `ant` refreshes an expired access token itself. When the refresh
token expires, the helper fails and Claude Code stops with an apiKeyHelper error;
run `ant auth login --profile <profile>` again. The route bills the organization
and workspace the profile is logged in to. Logging the same profile in to another
organization silently changes who the route bills, so give each account its own
profile.

Use the route ID wherever an agent name is accepted, including `aid run`, batch
`agent`, fallback lists and `--cascade`. The route runs the existing Claude Code
adapter. The route passes `--settings` JSON with `apiKeyHelper`, for example `/usr/bin/security find-generic-password -s
aid-anthropic-api -a account-ming -w`. Claude Code runs that helper and retrieves
the password; aid never reads it or puts it in the child environment, process
arguments or task logs. Any process running as the same user, including the
agent's shell, can still invoke the same keychain command and read the password.
The helper does not isolate the keychain from same-user processes.

Route children scrub `ANTHROPIC_API_KEY`, `ANTHROPIC_BASE_URL`,
`ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_USE_BEDROCK`, `CLAUDE_CODE_USE_VERTEX` and `CLAUDE_CODE_USE_FOUNDRY`,
including inherited and explicitly forwarded values, so the helper key is used
with Anthropic's API. Routes also pass `--setting-sources ""` to disable
user, project and local settings sources. Only their `permissions` objects are
carried forward into the aid-provided JSON (permission lists accumulate; scalar
values use the last source). Their `env`, hooks and helper overrides are not
loaded. Because administrator-managed settings outrank the inline helper, API
routes refuse launch when `/Library/Application Support/ClaudeCode/managed-settings.json`,
the adjacent `managed-settings.d` directory, or a `com.anthropic.claudecode.plist`
in `/Library/Managed Preferences` (including user subdirectories) exists. The
error names the source path without reading its contents. Plain `claude`
settings are unchanged. API routes reject `--container` at dispatch because their
helper requires host credentials.
An unreadable keychain item or token is handled by Claude Code; aid does not preflight secrets.
A subscription or environment-key init source stops the run and holds the route
instead of silently accepting different billing. Plain `claude` keeps its existing
behavior. The `aid credential` pool is independent of dispatch.

`aid agent quota --json` emits one JSON array with the same rows as the text view.
Agent rows (including ordinary custom agents) contain `id`, `kind: "agent"`,
`status` (the text view's uppercase label), and `detail` (the text detail).
API-route rows contain `id`, `kind: "api_route"`, `month` (`YYYY-MM`, UTC),
`spend_usd`, `budget_usd`, `unpriced_tasks`, `state` (`in_plan`, `overage`, or
`exhausted`), `pace_penalty` (true when the monthly pacing adjustment is negative),
`resets_at` (the first day of the next UTC month at midnight, RFC 3339), and
`hold` (the text view's hold detail when the route is held, otherwise `null`).
API-route `state` describes billing; a hold is reported only in `hold`. Field names are stable for menu consumers. No key or keychain identifiers
are included.

`aid agent list`, `aid agent quota` and `aid advise` include these routes;
`aid usage` groups each route separately. See [routing](dispatch-routing.md#api-account-billing)
for budget, pace and hold behavior.

## Project configuration

Store project defaults in `.aid/project.toml`. Prefer `aid project init` over
writing it from memory. Inspect the effective result with `aid project show`.
Use `aid project sync` to synchronize supported
project instructions and budgets.

Configuration discovery uses the checkout's own `.aid/project.toml` first; if absent in a linked worktree, it uses the main working tree's `.aid/project.toml`.

`aid run --dir PATH` resolves the target Git root and project config once per dispatch.
Project rules, default skills, state, knowledge, memories, and toolbox lookup use that
resolved context. Relative paths are resolved from the caller's working directory;
omitting `--dir` uses the caller's project. Outside Git, no project context or memories
are injected. A Git repository without `.aid/project.toml` still uses its scoped
memories and toolbox. State and knowledge come from the resolved checkout's `.aid/`.
Explicit `--skill` or `--no-skill` overrides that project's default skills, and
`--read-only` runs skip them.

`[project].id` is the **stable project identity** recorded on every dispatched
task. Main checkout and linked worktrees resolve to the same id. When no
`project.toml` exists, aid falls back to a path-based id of the main working
tree. Outside any git repository, tasks are stored with `project_id` unset
(the unattributed bucket). Historical tasks without a recorded identity stay
unattributed — aid does not invent one after the fact.

Common project controls include:

- default team and verification command;
- setup command and container image;
- `remote_build = "auto"` or `remote_build = "<box>"` in `.aid/project.toml` (`[project]`), overridden by `aid run --remote-build [BOX]`; batch `[defaults]` and per-task `remote_build` use the same values. A project `auto` default is ignored with a warning when `rbox` is not on `PATH` (the build stays local); an explicit `--remote-build` or a project default naming a box still fails without `rbox`;
- agent and model preferences;
- budget and duration limits;
- `max_task_cost` (USD, `[project]`): the task is stopped once its known cost exceeds it. A route with no known price (no exact catalog row, pricing override, or price-feed entry for the agent and model) records an unknown cost, so the ceiling cannot fire; dispatch then prints one warning and records one task event: `cost ceiling $X cannot be enforced: no known price for <agent>/<model or agent default>`. Priced routes and projects without the key are unaffected;
- GitButler mode;
- worktree naming prefix;
- audit and idle-recovery policy;
- artifact backup (`[backup]`, below).

### Project budget identity

A name-only `[[usage.budget]]` entry in the global configuration is a project
budget: its `name` must match the target task's `project_id`. Dispatch checks the
identity resolved for `--dir`, including relative directories and linked worktrees,
instead of the caller's working directory. Batch tasks and retries pass through the
same gate. With no `--dir`, normal caller-project discovery still applies. Outside
Git there is no project budget; configured per-agent budgets still apply.

Usage aggregation, `aid usage` budget rows, and TUI budget gauges use persisted
`project_id`, not the repository directory's basename. A project without declared
configuration uses its stable path-based identity, shared with its linked worktrees.
Historical rows with no `project_id` remain unattributed and are not guessed into a
project budget. Per-agent budgets still include those rows. Explicit external usage
counters continue to contribute to the configured budget.

Exhausted cost, token, or task caps reject dispatch before creating the task claim;
near-limit warnings and automatic budget mode use the same target scope. This is
a check against recorded usage, not a reservation of future concurrent spend.
`aid project init` / `aid project sync` still synchronize project budget settings
into the global configuration; this identity fix does not change synchronization
or configuration precedence. The model preference `--budget` is separate from
these enforced usage caps.

### Model feed caches

Model feed caches live at `~/.aid/prices.json` and `~/.aid/scores.json`, or directly
under `AID_HOME` when set. At startup's refresh check, missing or 24-hour-old caches
start a detached download with a 15-second curl timeout and a 10 MiB size limit.
Long-running callers reap completed downloads without blocking. Short commands can exit
while it runs. A `.part` younger than 60 seconds prevents a duplicate download;
the next refresh check validates `.ready` and atomically adopts it. Invalid, empty,
or server-stale responses are deleted without replacing the previous cache.

### Artifact backup

A `[backup]` table in `.aid/project.toml` uploads a bundle of a task's artifacts
to an off-machine target when the task reaches a terminal state. The first target
is `gdrive`, which shells out to the Google Workspace CLI (`gws`, install with
`npm install -g @googleworkspace/cli`, sign in with `gws auth login`); aid never
holds Drive credentials itself.

```toml
[backup]
target = "gdrive"
folder = "aid-backups/{project}"        # templates: {project} {date} {task_id} {branch}
include = ["export", "diff", "transcript"]   # default: all three
on = ["complete", "fail"]               # subset of complete, fail
```

`[backup.gdrive] folder = "..."` in `~/.aid/config.toml` supplies the default
folder when the project sets none; the built-in default is `aid-backups/{project}`.
`[backup.gdrive] binary = "/path/to/gws"` names the `gws` executable when it is
not on the PATH of the `aid` process that performs the upload (a detached worker
often lacks the shell's `nvm` directories).
Folder segments are created under My Drive when missing. `aid run --backup
TARGET[:FOLDER]` enables or redirects the backup for one task without project
config, `--no-backup` disables it, and `aid retry` inherits whichever was set.
The bundle is `<task_id>-<short_sha>.tar.gz` containing `export.md` (the
Markdown export), `diff.patch` (`aid show --diff`), and `transcript.jsonl` (the
raw task log) as selected by `include`. The upload runs synchronously and is
attempted once, after the post-run lifecycle of a task that ran, once the final
status, verify status and result file are persisted. Tasks ended by `aid stop`, by the background reaper (dead
worker, idle, timeout, pending or waiting timeout), or by a failure before the
agent started are not backed up. A missing `gws`, missing sign-in, API failure,
or invalid `[backup]` value is recorded as a milestone event on the task and
printed to stderr, counts as the task's one attempt, and never changes the
task's status, `latest_error`, or exit code.

### Remote tests for ai-dispatch

Tests and their compilation run on the build box through `rbox`, never on this Mac
(boss rule 2026-09-11). Set `AID_RELEASE_TEST_CMD='scripts/remote-test.sh'` for releases;
project verify is `scripts/remote-test.sh -- --bin aid`. AID starts verify outside the
agent sandbox, inheriting the operator's `AID_BUILD_BOX`, `RBOX_CONFIG`, and `PATH` with rbox.
When remote build is active, verify receives the task's resolved `AID_BUILD_BOX`, overriding the operator's value so both use the same checkout. Otherwise, export `AID_BUILD_BOX` as the configured rbox name; never commit the name. An unset
value fails clearly. Rbox requires a Git repository root with a committed HEAD and
ships uncommitted tracked edits; commit or stage new test files before remote verification.

The wrapper uses one `rbox exec` and runs the full workspace suite as the configured
non-root user, with no test skips. Checkouts live at `~/.rbox/work/<repo-name>/<checkout-id>`:
the Git common directory supplies the repo name, and the branch (short HEAD SHA when
detached) is sanitized to letters, digits, `_`, and `-`. All worktrees share
`$HOME/.rbox/target/<repo-name>`. Rbox owns sync, transport, streaming, and the box lock.
Use `--jobs N` (default 4, or `AID_BUILD_JOBS`), `--timeout S` (5400),
`--lock-timeout S` (3600), `-- <extra cargo test args>`, or `--dry-run` to print the command.
Exit 124 means the wait timed out and the job continues; 75 means the box lock was not
acquired; 66 means no tests matched the filter. Diagnostics name the job ID when
assigned (sync lock failure has no job yet).
Completed test exits retain their status and are identified by rbox's completion marker.
If the agent sandbox cannot reach Tailscale, stop at dry-run/fake-rbox checks; the
operator runs the live release-test path. Never fall back to local compilation.

### Project stage

`stage` in `[project]` states how mature the project is and sets the audit bar.
It is independent of `profile`, which sets budget, verify and rules.

| `stage` | Meaning | Audit report high rating |
|---|---|---|
| `prototype` | idea or draft; bugs expected | data loss, a security break, or a change unable to do what it was made for |
| `experimental` | development or experiment; bugs off the main path tolerated | data loss, a security break, or a broken main path that worked before |
| `stable` | production or maintenance | the full bar |

Unset audits exactly like `stable`. Any other value makes the whole `project.toml` invalid: aid warns
`ignoring invalid <path>` with the parse message (which can name a rejected value, never the whole line) and then runs as if the
project had no config, so a check that needs a project default, such as `--rigor critical`, can reject it. Under `prototype` and
`experimental`, audit-report tasks get the stage's narrower high rating appended to the report
instruction, so FIX or BLOCK needs one of those findings and everything else is a follow-up.
Every dispatched prompt for those stages also ends the project rules with one line on how much
polish the stage expects; it is added after the rules' size bound, so it never displaces a rule. `aid project show` and `aid hook session-start` print the stage.
The stage never relaxes an explicit `--audit`, `[audit] auto`, `--verify` or `--rigor critical`;
a profile's appended rules (for example production's cross-review) still apply, so pick a
profile that matches the stage. The external `aic` cross-auditor does not read the stage.

### Task profiles

Set `require_task_profile = true` to reject `aid run` calls that omit any of
`--difficulty`, `--budget`, `--urgency`, or `--rigor`. The built-in production
profile enables this automatically.

The removed `aid_gc` and `keep_worktrees_after_done` settings are invalid.
Artifact deletion is controlled only by explicit acceptance and custody GC.

## Agents and providers

```bash
aid agent
aid config agents
aid agent add local-agent
aid config clear-limit codex
aid byok --help
aid credential --help
```

Use `aid config agents` to see configured and detected agents. Built-in dispatch
probes binaries by their real CLI names, for example `grok` and `commandcode`
(not the generic `agent` alias used by cursor). `aid agent config <agent> --model <id>`
writes the per-agent default to `~/.aid/agent_config.toml`. That default is sticky:
`aid run` and `aid batch` use it whenever `--model` / `model =` is omitted, including
when a budget is declared. `--model` always wins. With no configured default, aid
uses the catalog model only for a declared `free` or `cheap` budget. `standard`
and `premium` leave the model unset so the CLI uses its own default (no `-m`).
Simple-task smart routing applies only when no budget is declared.
Stale `[gemini]` tables in `~/.aid/agent_config.toml` are ignored
without rewriting the file. Each stale key produces one warning per process naming
the file and key. Explicit requests such as `aid agent config gemini --model ...`
still fail with removal guidance.
A healthy default quota group preserves that unset model; a held default group
pins a model from the first healthy alternative group. Every dispatch reports
the effective model and source: `--model`, agent config, budget route,
`CLI config (no -m)`, or `CLI default (no -m)`; quota/budget routing overrides and
existing adapter defaults (Cursor, MiMoCode) are labeled separately.
`aid agent list --json` reports the default as `models.default` with
`models.default_source`, resolved exactly as `aid run <agent>` with no flags:
`sticky` (`aid agent config --model`), `custom_forced` (a custom agent's forced
model), `budget_route` (`selection.budget_mode`), or `cli_config` (the CLI's own
configured default: codex `model` in `config.toml` under the codex home). Both are `null` when aid cannot know
the default; it never names a catalog row instead. That order is the
precedence. A `cli_config` default is what the CLI runs when aid passes no
`-m`, so aid reports it and never replaces it with an older catalog row.
The codex home is `$CODEX_HOME` when set, else `~/.codex`; aid reads the codex
config from it and launches codex with the same `CODEX_HOME`.

Codex launches carry only the top-level `model_provider` and its selected
`model_providers.<id>` table from that home's `config.toml`. Exec, app-server
thread start/resume, and exec fallback receive identical overrides; the user's
config is never copied or linked into the app-server mirror. Absent or `openai`
selection leaves argv unchanged. Other built-in ids without tables carry only
selection. Custom-provider tasks remain accounted on the existing Codex route.

Carried provider keys are `name`, `base_url`, `env_key`, `env_key_instructions`,
`env_http_headers`, `wire_api`, `query_params`, `request_max_retries`,
`stream_max_retries`, `stream_idle_timeout_ms`, `requires_openai_auth`, and
`supports_websockets`. Unknown keys and invalid types refuse launch.
Inline credentials, including `experimental_bearer_token`, `http_headers`,
credential query parameters, and credentials embedded in URLs, refuse launch;
use `env_key` / `env_http_headers` to name environment variables instead.
These variables reach the child without credential values in argv. Home, path,
and other isolation controls cannot be credential variable references.
Malformed TOML refuses launch when a top-level provider selection is identified;
otherwise aid warns with the config path and launches with the default provider.

The global `[query]` table configures OpenRouter models and authentication for
`aid query`; it is separate from Codex provider `query_params`.

Register a local custom agent
with `agent add`. Use `clear-limit` only after confirming a provider's
rate-limit condition has cleared. Each custom agent has its own marker keyed on
its id (`rate-limit-<id>`), so one custom hitting quota does not hold the
others; `aid config clear-limit <custom-id>` clears that agent alone.
Built-in markers (`rate-limit-codex`, …) are unchanged.

Custom agent TOML may set `interactive_input = false` when its CLI does not
consume PTY stdin. The field defaults to `true` so existing custom agents keep
their historical steering, reply, respond, and idle-nudge behavior; it is
independent of the `streaming` output setting.

For providers that aidbar probes, dispatch may temporarily treat a
time-based, transient, or **Windowed** older marker as released when a
successful cache snapshot is newer than the marker and every **relevant**
usage window has headroom. A Windowed hold also requires at least one of
those windows to carry a dated `resets_at` — a bare percentage cannot end
it. A `NeedsHuman` hold (prepaid or plan-change) is never released by a
snapshot: used-percent readings say nothing about a spend or balance hold
(opencode refused at $19.37 of a $20 window). The marker remains on disk,
so stale, failed, missing, or unsupported provider readings do not release
it and the normal marker state returns on the next dispatch decision.

`aid advise` and `aid agent quota` may best-effort spawn `aidbar` when a mapped
cache is already stale. They do not run one `aidbar --no-cache` against the
whole provider set (that refresh is sequential and grok's HTTP timeout is 10s).
Until aidbar grows a per-id refresh flag, those commands stay on the disk
cache and do not promise current percents. `AID_QUOTA_REFRESH=0` disables the
spawn. `aid run` never spawns. A snapshot older than 15 minutes is tagged
`STALE` on quota display and is not treated as Held.

Quota exhaustion is read from two named channels and nowhere else: the CLI's
stderr, and the raw lines of its output stream. Within the stream, a refusal is
admitted only from an envelope the CLI itself opened — a structured error event —
never from an assistant message, a tool call, a tool result, or the event text
aid renders for the task board. Those are the model's words or aid's own, and
matching them wrote real holds on providers that were serving.

What may match depends on how strongly the text is attributed. A string inside a
CLI error envelope may match a generic token like `429`, `402` or `rate limit`,
because only the CLI could have put it there. A line with no envelope around it —
plain-text CLIs such as `agy`, and anything running under a PTY, where the
captured buffer is the rendered answer — must match that agent's own captured
refusal template. An agent whose refusal wording has never been captured stays
undetectable, which is the honest answer rather than a guess.

Codex custom `model_provider = "X"` selections use the route `codex-provider:X`.
Their holds are independent of the default `codex` ChatGPT route. A hold hint names
`aid config clear-limit codex-provider:X`; that command clears only X, while
`aid config clear-limit all` also discovers every Codex provider marker. Provider
ids accept only letters, digits, hyphens and underscores. ChatGPT plan snapshots
cannot release a custom provider hold or supply its billing/advice evidence.
A recognized custom provider usage-limit refusal without a stated reset requires manual clearing;
it does not inherit the default Codex plan's fallback reset clock. Stated reset
times and temporary capacity cooldowns still apply to that provider route.

Each launch and `aid retry` verify the live provider selection against the saved
route. A switch from X to Y refuses with `config.toml now selects …; task recorded …`;
select the recorded route before retry/resume. History keeps the recorded route.
Retries switched to another agent skip Codex route verification.
Tasks from v11.5.0 recorded the default route even when using a custom provider.
Their original provider cannot be recovered from the row; a live custom provider
therefore causes refusal. Start a new task on the intended provider instead.
Settings are not snapshotted: changing settings under the same id is allowed.
Known limits: pricing by route is not supported; every cost path uses OpenAI rates
and still enforces `--max-task-cost`. `aid agent quota` retains its ChatGPT plan
display. `--session` does not check whether the session belongs to another provider.

A hold ends in one of three ways, and `aid config agents` names which:

| Status | Ends when | Example |
|---|---|---|
| `rate-limited (try again at <time>)` | that time passes | codex usage limit |
| `rate-limited (until a dated <provider> snapshot with headroom …)` | a newer dated aidbar window shows headroom, or `clear-limit` | cursor premium `you're out of usage`; grok 402 `usage balance exhausted` (when aidbar probes grok) |
| `rate-limited (needs manual clear: aid config clear-limit <agent>)` | a person acts | spent opencode balance, copilot monthly/premium, oz `credentials are invalid`; grok 402 with no aidbar probe |

The Windowed class covers refusals that never state a reset time, but whose
wall is a dated billing window aidbar already probes. A percentage alone
cannot end them; `resets_at` must be present. A Windowed hold also requires
aidbar to actually probe the route: when no live snapshot source exists, the
recovery condition is unobservable, so the hold is human-cleared and `aid agent
quota` / `aid advise` name `aid config clear-limit` rather than promising a
dated snapshot that will never arrive. Cursor premium matches the
`Plan` window only — `On-demand` is never relevant for that group, even at
115%. The person-only class is prepaid or a plan change: a guessed cooldown
or a dated spend window would send work back to an account that still cannot
pay. A bare `429`/`402` with no recognised template is Degraded, not a hold:
`aid agent list --json` reports `degraded` with `used_percent`, `resets_at`, and
`source`; the session-start hook prints `DEGRADED`; `aid run` warns and still
dispatches. Dispatch is not diverted. An on-disk
`hold: manual` marker is re-read against the current signature table, so a
Windowed needle written before this class existed still classifies as
Windowed rather than as a person hold.

Codex's “Selected model is at capacity” refusal and a final error after
exhausted 503 reconnects create a two-minute model hold (minute precision).
This is transient provider capacity, separate from quota or plan walls.
`aid advise` identifies the held model and expiry. Expiry, successful use of
that model, or `aid config clear-limit <agent>` clears the hold normally;
quota snapshots do not release model-capacity holds.

An agent whose plan splits one allowance into tiers is marked per tier. Cursor
meters a single premium pool that every model except `auto` draws on, so a
premium refusal holds those models while `auto` stays dispatchable;
`aid config clear-limit cursor` clears both. Droid's Factory plan meters a
weekly or 5-hour `standard` pool separately from Droid Core, so a standard 402
holds those models while Core stays dispatchable, and a Core 402 holds Core
while standard stays dispatchable. Weekly and monthly Droid Core refusals on
provider JSON error events on stdout use `resets in N days` as a dated hold;
raw stderr and assistant/tool output cannot set Core holds.
Claude rejected `seven_day` events use `resetsAt` up to eight days out.
A droid 402 that names neither pool —
including `reload your tokens` — holds the whole agent,
even when a model was on the dispatched route.
`aid config clear-limit droid` clears both. A group hold is not an agent hold:
`aid agent list` and `aid agent quota` report it as `PARTIAL` (still dispatchable
on clear tiers), not `LIMITED` or `OK`. STATUS now matches dispatch: a snapshot
that releases a route for `aid run` also clears LIMITED / PARTIAL. A hold only
a person ends is shown as `needs human: <first line of the stored message> —
fix, then aid config clear-limit <agent>` on `aid agent list`, the session-start
hook, and `aid doctor` — never a bare `LIMITED`. Clock and windowed holds still
print `LIMITED` / `LIMITED (resets HH:MM)`. aid never invents a reset time it
did not observe.

Use `aid byok` for custom OpenAI-compatible endpoints. Use `aid credential` to
manage named credential-pool entries; never place secret values in prompts,
task output, committed project configuration, or skills.

## Skills and templates

```bash
aid config skills
aid config prompt-budget
aid config templates
aid run codex "Implement parser" --skill implementer
aid run codex "Fix parser" --template bug-fix
```

Bundled methodology skills are installed under `~/.aid/skills`. The official
`aid-guide` directory is release-managed and refreshed by `aid init`. Put
personal instructions in a different skill name.

Long task prompts receive full skill methodology; short prompts may receive
only compact references to control prompt cost. Use `--no-skill` to suppress
automatic methodology injection.

## Store, tools, and teams

```bash
aid store browse
aid store show publisher/package
aid store install publisher/package
aid store update
aid tool --help
aid team --help
```

Inspect a store package before installing it. Treat installed skills, agents,
and scripts as executable supply-chain inputs.

## Containers, hooks, and MCP

```bash
aid container build aid-dev --file Containerfile
aid container list
aid hook --help
aid mcp
```

Use containers for isolated execution when a task needs reproducible
dependencies. Hooks run commands and therefore require the same trust review as
scripts. Completion hook payloads include additive `outcome` and
`verify_status` fields alongside the existing lifecycle `status`. `aid mcp`
exposes AID operations over stdio JSON-RPC for an MCP host; its task views
likewise include `outcome` and `verify_status`. Its `classify` tool runs the
same path as `aid classify`; see [classify.md](classify.md).

## Maintenance

```bash
aid doctor
aid clean --dry-run
aid changelog
aid upgrade
```

`doctor` is diagnostic. It lists NeedsHuman agent holds with the stored first
line and unlock command, and must not prune unaccepted artifacts. Run cleanup in
dry-run mode first. `clean` retains task records, event detail, and custody evidence
and does not replace `aid gc --task`. See [maintenance.md](maintenance.md) for
historical output retention, daily trimming, and explicit `aid clean --vacuum`.
