KB consulted: Prior incidents showed that a running row can outlive its agent. This investigation
checked both recovery of dead workers and preservation of newly started workers after long waits.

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

## Behavior and limits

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
