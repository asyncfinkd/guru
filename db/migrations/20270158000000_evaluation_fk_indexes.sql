-- Gate 4 evaluation data: index the foreign keys that deletes and lookups follow. Without them deleting an import
-- (cascade to snapshots / links / structure rows), the orphan-campaign cleanup in `delete_import` (`not exists` by
-- campaign) and every campaign delete (cascade to rows / snapshots / links / iterations) scan the whole tables of
-- every tenant; `latest_structure` scans `evaluation_structure_rows` on every structure preview and commit.
create index evaluation_snapshots_import_idx on evaluation_snapshots (import_id);
create index evaluation_links_import_idx on evaluation_links (import_id);
create index evaluation_structure_rows_import_idx on evaluation_structure_rows (import_id);

create index evaluation_rows_campaign_idx on evaluation_rows (campaign_id);
create index evaluation_snapshots_campaign_idx on evaluation_snapshots (campaign_id);
create index evaluation_links_campaign_idx on evaluation_links (campaign_id);
create index evaluation_iterations_campaign_idx on evaluation_iterations (campaign_id) where campaign_id is not null;

-- `delete_import` restores the imports a deleted one superseded.
create index evaluation_imports_superseded_by_idx on evaluation_imports (superseded_by) where superseded_by is not null;
