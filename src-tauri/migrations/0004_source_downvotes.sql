-- Per-article downvotes cast from the daily digest, tallied per source.
--
-- Keyed by (source_id, item_link) rather than items.iid: sync adoption drops a
-- source's items and re-fetches them under new iids, and the record has to
-- outlive that. Un-downvoting deletes the row.

CREATE TABLE source_downvotes (
    source_id  INTEGER NOT NULL REFERENCES sources(sid) ON DELETE CASCADE,
    item_link  TEXT    NOT NULL,
    created_ms INTEGER NOT NULL,
    PRIMARY KEY (source_id, item_link)
);

UPDATE schema_meta SET value = '4' WHERE key = 'version';
