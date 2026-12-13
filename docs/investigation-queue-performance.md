KB consulted: Previous incidents covered worker liveness and admission rules. No direct
measurement of queue cleanup or capacity checks was found.

# Queue polling cost

The CLI startup path and long-running waits invoke background reconciliation. At `ea187104`
the pending and waiting passes each loaded every active task including both prompt fields.
A stale grouped wait also fetched every task in its group. Admission counted workers by
loading and sorting all running, stalled and input-blocked task records.

## Reproduction and results

Confirmed with a non-text sentinel in `resolved_prompt`. The original pending cleanup failed
while decoding the unrelated field. Cleanup now reads queue IDs, timestamps and groups for
the relevant status only. It reloads expired pending tasks to check their current state.
The running-worker pass retains the original prompt for crash recovery and omits the
expanded prompt. Admission uses an indexed count. Each group needs at most one existence
check per waiting pass, including groups with extensive completed history.

Run `cargo test --workspace --bin aid queue_poll_ -- --nocapture --test-threads=1` on the
same machine for each revision. The baseline uses the same fixture against the original code.
The in-memory database has 1,024 tasks in one group with 8 KiB of resolved prompt each.
Of these, 512 are waiting (256 over the age limit), 32 are pending, 16 are running and
464 are done. Active work blocks the stale waits. Each operation runs once to warm up,
then eleven times. The table shows median microseconds in a debug test build.

| Operation | Baseline | Narrow reads |
| --- | ---: | ---: |
| Pending cleanup | 34,533 | 150 |
| Waiting cleanup | 87,489 | 3,146 |
| Capacity check | 969 | 112 |

The measurements cover these operations only. They exclude CLI startup, disk latency,
worker process probes and actual timeout writes. Capacity includes the host-dependent
soft-limit warning. Tests assert behavior independently of timings.
