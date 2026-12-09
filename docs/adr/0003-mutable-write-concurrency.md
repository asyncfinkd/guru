# ADR 0003 — Concurrency for mutable writes

Status: accepted

Use a version and client-supplied If-Match for editable aggregates with a
versioned contract. Check the version inside the write transaction and return
409 with the current state when it does not match.

For existing operation-based endpoints where requiring a new header would
break callers, prefer atomic field or collection updates. If validation or
mutation needs a snapshot, compare the state being replaced in the write
itself and reload and reapply the operation at most three times. Report 429
when contention exhausts the retry limit. Related writes must commit together,
and must not restore untouched data from an earlier snapshot.

RSYA group edits and placement edits use snapshot checks. RSYA volume entries
and their stamps commit together. Updating the evidence link updates the
timestamp without rewriting the goal or counter of the latest count.
