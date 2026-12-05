-- The activity log is gone: per-request details are now one `tracing` line each, kept in Loki
-- (docs/DEPLOY.md). Decision 2026-12-05: drop the table and its rows.
drop table if exists activity_log;
