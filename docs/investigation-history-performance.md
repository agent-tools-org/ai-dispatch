KB consulted: A running task can outlive its agent. Preserve the distinctions between
worker state, actual progress, and automatic nudges when measuring history queries.

# History scan costs

At `6a6ea594` both the waiting prompt lookup and the liveness summary materialize the
entire event history. Family scoring loads all task columns and filters the resulting
records separately for each candidate.

## Reproduction

Use `cargo test --workspace --bin aid history_scan_ -- --nocapture --test-threads=1`.
The benchmark reports medians over eleven warm reads after one warm-up. Each in-memory
fixture has 1,024 rows. Event timestamps are tied. The last event records steering and
the preceding one contains the waiting prompt. Other events have 8 KiB of metadata.
The advice fixture uses an isolated model cache and 8 KiB of expanded context per task.
Five failed refactoring runs and 1,019 successful research runs share an observed family.

Confirmed on the baseline with a non-text sentinel in one unrelated expanded prompt.
Its decoding error discarded all family history and changed the category bonus from
-5 to 0. The measured reads run before the sentinel is installed.

## Changes

Waiting and activity readers now walk the timestamp and ID index newest first, borrowing
text from SQLite. They still validate every row, including older setup rows. Only a
candidate prompt or control message needs JSON parsing. The same serde rules apply to
duplicate keys, escaped names and invalid JSON. A test caught an initial filter that
mistook steering events for activity. The filter now uses the same key lists as the
progress predicate.

Family scoring selects observed, finished task outcomes and accumulates success counts
once per agent and model group. Five category samples still take precedence over the
whole-family rate. Read-only, verification and delivery rules are checked against full
task records. Unverified results and requested-only models remain excluded.

## Focused run

| Operation | Baseline median (µs) | Updated median (µs) |
| --- | ---: | ---: |
| Latest waiting prompt | 125,479 | 3,722 |
| Liveness summary | 126,018 | 14,783 |
| Advice including family scores | 58,330 | 23,130 |

These are debug-build measurements of the fixtures above. The event readers still scan
all rows, and histories containing escaped JSON or frequent control keys need more parsing.
The checks assert result equivalence and prompt isolation independently of timing.
