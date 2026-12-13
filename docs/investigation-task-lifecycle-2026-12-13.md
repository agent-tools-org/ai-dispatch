KB consulted: Prior incidents showed that a running row can outlive its agent. This investigation
checked both recovery of dead workers and preservation of newly started workers after long waits.
Prior reports of fallback worktree conflicts also prompted a check for duplicate dispatch.

# Batch scheduling and worker recovery

Nine regression cases failed against the behavior at `b07f912c`. The fixtures use isolated stores,
synthetic process probes and local agents. They do not require live provider access.

## Confirmed failures

| Scenario | Observed before the fix | Required behavior |
| --- | --- | --- |
| A dependency failed | The original row stayed waiting and a new row appeared | Skip the original ID |
| Launch failed with one slot | Independent work and the failure hook were skipped | Keep scheduling |
| A waiter was stopped | Dispatch counted it as failed | Keep it stopped and skip dispatch |
| Two batches requested one ID | Both held the same waiting ID | Reserve distinct rows |
| A ready waiter expired at capacity | Fallback was attempted immediately | Queue it until a slot opens |
| Two parents had explicit retries | Repeating batch retry grew four rows to six | Keep four rows |
| A new worker had queued for 25 hours | The reaper expired it | Measure from the first run transition |
| A waiter entered pending after 20 minutes | Preparation timed out immediately | Start a new budget |
| Worker stderr was a directory | Recovery returned an I/O error | Record failure and continue |

## Recovery from an input wait

The existing `buffered_log_growth_leaves_await_without_stdin_response` end-to-end test also
timed out in `awaiting_input`. The PTY monitor published that status before measuring log sizes.
An observer could see the new status, let the agent append its only progress line, and have
that line included in the initial measurement. The monitor now samples sizes first. The test
requires a return to running, exactly one recovery event, and a successful finish. It exercises
the race without forcing that precise interleaving.

## Initial behavior and limits at `942ece47`

- The batch scheduler reserves each ID with an insert. A collision on an explicit ID tries a numeric
  suffix. Once reserved, dispatch can only claim a waiting row. A stop wins over a later claim.
- A timed-out waiter held no slot. Its fallback must acquire one, and a queued fallback is processed
  once. The queue belongs to the current coordinator and is not persisted across coordinator exits.
- A waiting placeholder entering pending gets the full task's creation time. The original enqueue
  timestamp is no longer available from that field. Running tasks use `started_at` when present.
- Batch retry skips a parent only when a same-group child records an explicit retry. Ordinary
  subtasks do not supersede parents. Two simultaneous retry commands can still select the same row
  before either creates a child.

## Reproduction

Run `cargo test --workspace --bin aid -- lifecycle_round_` for the nine cases and a tenth check
that drains the fallback queue. The existing end-to-end test
`batch::board_shows_skipped_batch_task_when_dependency_fails` also checks that the ID printed
by the skip diagnostic is visible on the board.

At `942ece47`, the PTY recovery case passed three targeted runs. The subsequent
`cargo test --workspace --no-fail-fast` run passed 4,188 tests with 22 ignored and no failures,
excluding the targeted reruns and a nested filtered test invocation.

## Follow-up on retry ownership and interrupted fallback

Six checks failed on the implementation at `d06888fb`. A retry passed selection with either a
live coordinator or a competing retry. Reopening the database after a wait timeout selected the
original agent instead of the first configured fallback. Three shell-backed cases also showed
two launches for a single failed attempt, one from the worker and one from the batch coordinator.
The first fallback did not supersede the original row for a subsequent batch retry.

- Coordinators take shared locks on their workgroups before reserving IDs. A competing
  `aid batch retry <group>` needs an exclusive lock from selection through dispatch.
  Contention returns a busy error. Process exit releases the lock even if the file remains.
- An explicit batch cascade names the attempt whose first fallback belongs to the coordinator.
  The worker leaves that step to the coordinator. The resulting child has a distinct
  `batch_fallback` origin so later retries skip the original attempt. This origin does not
  authorize restarting a stopped parent. Unrelated children do not count as replacements.
- Before recording a wait timeout, the scheduler saves the launch arguments without inline
  environment values. Reopening the database preserves the fallback order, target directory
  and forwarded variable names. Live scheduling and recovery use the same route selection.

After an interrupted coordinator exits, use `aid batch retry <group>` to resume eligible attempts.
An explicit `--agent` takes precedence. If no authorized fallback is available, the retry reports
the problem. The command does not recreate the entire dependency graph, restore queue order or
restart a coordinator automatically. Rows written by earlier versions lack the recovery metadata.
The lock coordinates processes using the same database directory and the new locking protocol.

The focused suite at `b53cee6a` passed 117 checks, including all six failures above.
The cross-process case is in `tests/common/e2e_batch.rs`. It holds a shared lock while invoking
the CLI, then releases it and verifies that a successful fallback is not repeated.
At `765a8970`, the full workspace run passed 4,192 tests with 22 ignored and no failures,
including that cross-process case. These checks use local agent fixtures.

## Follow-up on verification and multi-step cascades

The prior fallback and retry reports suggested checking the full attempt chain. Four CLI
checks failed against `c1eb6a1f` using shell agents.

| Scenario | Observed result |
| --- | --- |
| Parallel wait, first fallback succeeded | The summary reported success but the CLI failed on the parent ID |
| Sequential wait, every attempt failed | The CLI exited successfully and named the original attempt |
| Two configured peers, only the second worked | The batch skipped the dependent after the first peer failed |
| Parent verifier held open | The dependent was skipped before the verifier returned |

The scheduler now tracks one current attempt for each input. Earlier attempts contribute to
cost only. A batch may follow a second explicit fallback when the failed attempt owns a saved
list with entries left. Every transition consumes an entry. Automatic selection still has one
attempt. The worker and batch coordinator use the same attempt ID to decide which one owns the
next transition.

A worker can record `done` before verification and delivery finish. The batch poller checks the
worker's settlement state and rereads the outcome before resolving dependencies. The `--wait`
flag follows the final attempts in sequential, parallel and dependency-based batches. The raw
status field can still show provisional completion to consumers outside the batch scheduler.

## Verification before acceptance

Confirmed at `c944e3ed` with both disabled settlement checks. While a shell verifier was
blocked on a file, a direct database read returned `done` and a separate `aid accept`
process accepted the task. Both checks failed before the verifier was released.

For default runs the agent exit transaction keeps a writable task with configured verification in
`running` with reason `verifying`. Agent usage and exit information are persisted immediately.
A failed verification moves directly to `failed`. Other recorded outcomes retain their
existing classifications. Subsequent delivery checks can still refine a provisional success.
The batch scheduler therefore continues to wait for worker settlement.

Two more regressions were reproduced during the change. An older worker's unsealed
`done` row with pending verification still allowed acceptance. Also, `unstick --escalate`
could change a verifying task to `stalled` and prevent its result from settling. Acceptance
now checks the older row shape, and a conditional status write protects the verifier from
stale agent controls. A user stop or worker failure can still win. Live verification uses
its own deadline while the worker hard cap and dead-worker recovery remain in effect.

Caller-owned executions have a distinct receipt contract. Three lifecycle tests showed that
deferring their task status broke the required terminal-but-unsettled window. They keep the
agent exit status and a separate worker settlement indicator. The acceptance check covers
both this window and older workers. A stopped parent still reports an explicit refusal if a
late verification failure requests a retry.

The default shell evidence test previously expected `done` while the verifier was blocked,
contradicting the settlement test. It now checks the active status, pending verification,
reason, agent exit code and absent completion timestamp, then the final status and evidence
for both verifier exit paths.
