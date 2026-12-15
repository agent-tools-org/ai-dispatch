# Batch and Collaboration Workflows

## Batch task graph

Generate a maintained example:

```bash
aid batch init
aid batch tasks.toml --analyze
aid batch tasks.toml --parallel --max-concurrent 3 --wait
```

Use `[defaults]` for shared agent, directory, verification, team, fallback,
context, skill, and declared `difficulty`, `budget`, `urgency`, and `rigor`.
Each `[[task]]` may override those dimensions and `kind`. Every task needs an
explicit `agent` — `auto` and empty agent are rejected; use `aid advise` to
choose. Use unique names, prompts, worktrees, and `depends_on` edges. Prefer
dependencies over parallel tasks editing overlapping files.

Useful controls:

- `--analyze` reports likely path conflicts.
- `--parallel` enables concurrent ready tasks.
- `--max-concurrent` caps concurrency.
- `--wait` blocks for the group result.
- `--dry-run` validates without dispatch.
- `--yes` or `--no-prompt` supports non-interactive automation.
- `--var key=value` supplies batch interpolation variables.

With `--wait`, follow the final attempt for each task. Dependencies wait for the
parent's verification and any authorized fallback attempts. A skipped dependency
keeps the task ID reserved for it. Time spent waiting for a slot does not consume
the worker's execution budget.

Run `aid batch retry` after the batch coordinator finishes. If the workgroup is busy,
wait for the active batch or retry to finish before trying again. Retries skip
attempts already superseded by a fallback.

The batch coordinator's failed-task fallback is authorized per task by its own
`fallback` list (including an inherited `[defaults] fallback`). A sibling's fallback
never authorizes another task. Set `[defaults] auto_fallback = true` explicitly to
let the coordinator use automatic advice for tasks without a fallback list. This
setting governs only the coordinator: dispatch to a held agent, a worker's quota
continuation and `aid batch retry` of a task whose agent is held follow their own
rules. Held dispatch requires an explicit cascade; explicit batch retry can select
another agent. Provider capacity creates no automatic continuation or agent substitution.

Retry failed batch members with `aid batch retry --help`; preserve the original
workgroup so history remains connected. A same-agent batch retry resumes the
latest recorded session when the agent supports resume; switching agents clears it.
Authorized automatic failed-task fallback retains the first launchable
advice candidate's model and complete task profile; Claude is always excluded
from automatic cascades. Saved dispatch arguments are authoritative for retries;
category and stored profiles are legacy fallbacks only when saved arguments are
absent. Explicit fallback lists preserve order, custom names and remaining entries;
failed-task `auto_fallback` never replaces an exhausted saved list with automatic
advice. Explicit `aid batch retry` can use advice when that list is empty and the
agent is held. Batch fallback
restores runtime `env`, `env_forward` and the shared directory from the current
specification; saved dispatch arguments omit environment values.

## Workgroups

```bash
aid group create release --context docs/plan.md
aid group list
aid group show <group-id>
aid group summary <group-id>
aid group broadcast <group-id> "Integration starts now"
aid group cancel <group-id>
```

Groups organize tasks and shared context. Group deletion is administrative; do
not treat it as artifact acceptance or cleanup.

## Findings

```bash
aid group finding add <group-id> \
  --title "Race in scheduler" \
  --severity high \
  "Workers can claim the same task"
aid group finding list <group-id>
```

Use findings for reviewable evidence with source task, file, line, category,
confidence, verdict, score, and note metadata. Use `aid group finding --help`
for exact subcommands and flags.

## Teams

```bash
aid team list
aid team show dev
aid team create dev
```

Teams provide reusable agent and instruction groupings. Select them with
`aid run --team` or batch defaults. Preferred agents boost `aid advise` scoring;
they do not silently pick an agent for dispatch.

## Memory

```bash
aid memory add convention "Use explicit Result types" --tier critical
aid memory list
aid memory search "Result"
aid memory update <memory-id> "Updated convention"
aid memory history <memory-id>
```

Use memory for durable project knowledge that should influence future tasks.
Keep entries specific, non-obvious, and attributable. Use `forget` only when
the fact should no longer be available; use `update` when preserving history is
important.

## Knowledge graph

```bash
aid kg add --help
aid kg query --help
aid kg timeline --help
aid kg invalidate --help
aid kg search --help
aid kg stats
```

Use the knowledge graph for temporal entity relationships. Invalidate facts
that cease to be true instead of silently overwriting history.

## Batch review and acceptance

Review each task independently, even when the group succeeds. Check the outcome
first. Use the compact summary if you already know that member's request.

```bash
aid group summary <group-id>
aid show <task-id> --json --brief
aid show <task-id> --summary --brief
aid show <task-id> --diff
aid accept <task-id>
aid gc --task <task-id>
```

A group summary, group merge, or successful dependency graph never constitutes
principal acceptance for every member.
