use crate::models::*;
use sqlx::SqlitePool;

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub mod groups {
    use super::*;

    pub async fn list(pool: &SqlitePool) -> sqlx::Result<Vec<Group>> {
        sqlx::query_as("SELECT gid, name, expanded, position FROM groups ORDER BY position, gid")
            .fetch_all(pool)
            .await
    }

    pub async fn create(pool: &SqlitePool, name: &str) -> sqlx::Result<Group> {
        let next_pos: i64 =
            sqlx::query_scalar("SELECT COALESCE(MAX(position) + 1, 0) FROM groups")
                .fetch_one(pool)
                .await?;
        sqlx::query_as(
            "INSERT INTO groups (name, position) VALUES (?, ?) \
             RETURNING gid, name, expanded, position",
        )
        .bind(name)
        .bind(next_pos)
        .fetch_one(pool)
        .await
    }

    pub async fn rename(pool: &SqlitePool, gid: i64, name: &str) -> sqlx::Result<()> {
        sqlx::query("UPDATE groups SET name = ? WHERE gid = ?")
            .bind(name)
            .bind(gid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_expanded(pool: &SqlitePool, gid: i64, expanded: bool) -> sqlx::Result<()> {
        sqlx::query("UPDATE groups SET expanded = ? WHERE gid = ?")
            .bind(expanded)
            .bind(gid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_position(pool: &SqlitePool, gid: i64, position: i64) -> sqlx::Result<()> {
        sqlx::query("UPDATE groups SET position = ? WHERE gid = ?")
            .bind(position)
            .bind(gid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn delete(pool: &SqlitePool, gid: i64) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM groups WHERE gid = ?")
            .bind(gid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn find_or_create_in_tx(
        tx: &mut sqlx::SqliteConnection,
        name: &str,
    ) -> sqlx::Result<Group> {
        if let Some(existing) = sqlx::query_as::<_, Group>(
            "SELECT gid, name, expanded, position FROM groups WHERE name = ?",
        )
        .bind(name)
        .fetch_optional(&mut *tx)
        .await?
        {
            return Ok(existing);
        }
        let next_pos: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM groups",
        )
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query_as(
            "INSERT INTO groups (name, position) VALUES (?, ?) \
             RETURNING gid, name, expanded, position",
        )
        .bind(name)
        .bind(next_pos)
        .fetch_one(&mut *tx)
        .await
    }
}

pub mod sources {
    use super::*;

    pub async fn list(pool: &SqlitePool) -> sqlx::Result<Vec<Source>> {
        sqlx::query_as(
            "SELECT sid, url, icon_url, name, open_target, last_fetched_ms, service_ref, \
                    fetch_frequency, text_dir, hidden, group_id, position, etag, last_modified \
             FROM sources \
             ORDER BY group_id IS NULL, group_id, position, sid",
        )
        .fetch_all(pool)
        .await
    }

    pub async fn get(pool: &SqlitePool, sid: i64) -> sqlx::Result<Source> {
        sqlx::query_as(
            "SELECT sid, url, icon_url, name, open_target, last_fetched_ms, service_ref, \
                    fetch_frequency, text_dir, hidden, group_id, position, etag, last_modified \
             FROM sources WHERE sid = ?",
        )
        .bind(sid)
        .fetch_one(pool)
        .await
    }

    pub async fn create(pool: &SqlitePool, input: NewSource) -> sqlx::Result<Source> {
        let next_pos: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM sources WHERE group_id IS ?",
        )
        .bind(input.group_id)
        .fetch_one(pool)
        .await?;
        sqlx::query_as(
            "INSERT INTO sources \
                (url, name, icon_url, group_id, open_target, fetch_frequency, text_dir, position) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             RETURNING sid, url, icon_url, name, open_target, last_fetched_ms, service_ref, \
                       fetch_frequency, text_dir, hidden, group_id, position, etag, last_modified",
        )
        .bind(&input.url)
        .bind(&input.name)
        .bind(&input.icon_url)
        .bind(input.group_id)
        .bind(input.open_target.unwrap_or(0))
        .bind(input.fetch_frequency.unwrap_or(0))
        .bind(input.text_dir.unwrap_or(0))
        .bind(next_pos)
        .fetch_one(pool)
        .await
    }

    pub async fn rename(pool: &SqlitePool, sid: i64, name: &str) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET name = ? WHERE sid = ?")
            .bind(name)
            .bind(sid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_group(
        pool: &SqlitePool,
        sid: i64,
        group_id: Option<i64>,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET group_id = ? WHERE sid = ?")
            .bind(group_id)
            .bind(sid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_icon_url(
        pool: &SqlitePool,
        sid: i64,
        icon_url: Option<String>,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET icon_url = ? WHERE sid = ?")
            .bind(icon_url)
            .bind(sid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_fetch_frequency(
        pool: &SqlitePool,
        sid: i64,
        fetch_frequency: i64,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET fetch_frequency = ? WHERE sid = ?")
            .bind(fetch_frequency)
            .bind(sid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_hidden(pool: &SqlitePool, sid: i64, hidden: bool) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET hidden = ? WHERE sid = ?")
            .bind(hidden)
            .bind(sid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_last_fetched(
        pool: &SqlitePool,
        sid: i64,
        last_fetched_ms: i64,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET last_fetched_ms = ? WHERE sid = ?")
            .bind(last_fetched_ms)
            .bind(sid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn delete(pool: &SqlitePool, sid: i64) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM sources WHERE sid = ?")
            .bind(sid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_cache_headers_in_tx(
        tx: &mut sqlx::SqliteConnection,
        sid: i64,
        etag: Option<&str>,
        last_modified: Option<&str>,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET etag = ?, last_modified = ? WHERE sid = ?")
            .bind(etag)
            .bind(last_modified)
            .bind(sid)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }

    pub async fn set_last_fetched_in_tx(
        tx: &mut sqlx::SqliteConnection,
        sid: i64,
        last_fetched_ms: i64,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET last_fetched_ms = ? WHERE sid = ?")
            .bind(last_fetched_ms)
            .bind(sid)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }

    // Sync (updateSources): insert a remote-backed source carrying its
    // service_ref. Only called when no local source shares the URL, so the
    // UNIQUE(url) constraint won't trip. group_id is left NULL (group import
    // is a later sync PR).
    pub async fn create_remote_in_tx(
        tx: &mut sqlx::SqliteConnection,
        url: &str,
        name: &str,
        service_ref: &str,
    ) -> sqlx::Result<i64> {
        let next_pos: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM sources WHERE group_id IS NULL",
        )
        .fetch_one(&mut *tx)
        .await?;
        let sid: i64 = sqlx::query_scalar(
            "INSERT INTO sources (url, name, service_ref, position) VALUES (?, ?, ?, ?) \
             RETURNING sid",
        )
        .bind(url)
        .bind(name)
        .bind(service_ref)
        .bind(next_pos)
        .fetch_one(&mut *tx)
        .await?;
        Ok(sid)
    }

    // Sync (group import): assign a source to a group within the transaction.
    pub async fn set_group_in_tx(
        tx: &mut sqlx::SqliteConnection,
        sid: i64,
        group_id: Option<i64>,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET group_id = ? WHERE sid = ?")
            .bind(group_id)
            .bind(sid)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }

    // Sync (updateSources adoption): adopt an existing local source as remote.
    pub async fn set_service_ref_in_tx(
        tx: &mut sqlx::SqliteConnection,
        sid: i64,
        service_ref: &str,
    ) -> sqlx::Result<()> {
        sqlx::query("UPDATE sources SET service_ref = ? WHERE sid = ?")
            .bind(service_ref)
            .bind(sid)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }

    // Sync (updateSources adoption): drop all items of a source so the service
    // can re-supply them with their service_ref mapping (mirrors the original).
    pub async fn delete_items_in_tx(
        tx: &mut sqlx::SqliteConnection,
        sid: i64,
    ) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM items WHERE source_id = ?")
            .bind(sid)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }

    // Sync (updateSources): delete a source removed on the service side. The
    // items FK is ON DELETE CASCADE, so its items go with it.
    pub async fn delete_in_tx(
        tx: &mut sqlx::SqliteConnection,
        sid: i64,
    ) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM sources WHERE sid = ?")
            .bind(sid)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }

    // For OPML import: try to insert; if the URL already exists (UNIQUE),
    // skip silently. Returns true iff a row was inserted.
    pub async fn insert_or_ignore_in_tx(
        tx: &mut sqlx::SqliteConnection,
        url: &str,
        name: &str,
        group_id: Option<i64>,
    ) -> sqlx::Result<bool> {
        let next_pos: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM sources WHERE group_id IS ?",
        )
        .bind(group_id)
        .fetch_one(&mut *tx)
        .await?;
        let res = sqlx::query(
            "INSERT OR IGNORE INTO sources (url, name, group_id, position) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(url)
        .bind(name)
        .bind(group_id)
        .bind(next_pos)
        .execute(&mut *tx)
        .await?;
        Ok(res.rows_affected() == 1)
    }
}

pub mod rules {
    use super::*;

    pub async fn list_for_source(
        pool: &SqlitePool,
        source_id: i64,
    ) -> sqlx::Result<Vec<SourceRule>> {
        sqlx::query_as(
            "SELECT rid, source_id, position, filter_type_mask, filter_search, filter_match, \
                    action_read, action_star, action_hide, action_notify \
             FROM source_rules WHERE source_id = ? ORDER BY position, rid",
        )
        .bind(source_id)
        .fetch_all(pool)
        .await
    }

    pub async fn create(pool: &SqlitePool, input: NewRule) -> sqlx::Result<SourceRule> {
        sqlx::query_as(
            "INSERT INTO source_rules \
                (source_id, position, filter_type_mask, filter_search, filter_match, \
                 action_read, action_star, action_hide, action_notify) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) \
             RETURNING rid, source_id, position, filter_type_mask, filter_search, filter_match, \
                       action_read, action_star, action_hide, action_notify",
        )
        .bind(input.source_id)
        .bind(input.position)
        .bind(input.filter_type_mask)
        .bind(input.filter_search)
        .bind(input.filter_match)
        .bind(input.action_read)
        .bind(input.action_star)
        .bind(input.action_hide)
        .bind(input.action_notify)
        .fetch_one(pool)
        .await
    }

    pub async fn update(pool: &SqlitePool, rid: i64, patch: RulePatch) -> sqlx::Result<()> {
        sqlx::query(
            "UPDATE source_rules SET \
                position = ?, filter_type_mask = ?, filter_search = ?, filter_match = ?, \
                action_read = ?, action_star = ?, action_hide = ?, action_notify = ? \
             WHERE rid = ?",
        )
        .bind(patch.position)
        .bind(patch.filter_type_mask)
        .bind(patch.filter_search)
        .bind(patch.filter_match)
        .bind(patch.action_read)
        .bind(patch.action_star)
        .bind(patch.action_hide)
        .bind(patch.action_notify)
        .bind(rid)
        .execute(pool)
        .await?;
        Ok(())
    }

    pub async fn delete(pool: &SqlitePool, rid: i64) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM source_rules WHERE rid = ?")
            .bind(rid)
            .execute(pool)
            .await?;
        Ok(())
    }
}

pub mod items {
    use super::*;

    pub async fn list(
        pool: &SqlitePool,
        source_id: Option<i64>,
        // Restrict to sources in this group (a whole-group feed). Independent of
        // source_id; the sidebar passes one or the other, never both. An empty
        // group yields an empty IN-set, so no items — which is the desired view.
        group_id: Option<i64>,
        has_read: Option<bool>,
        starred: Option<bool>,
        // false → normal views (hidden items excluded); true → the Hidden bin
        // (only hidden items). The sidebar/normal feed always passes false.
        hidden: bool,
        limit: i64,
        offset: i64,
    ) -> sqlx::Result<Vec<Item>> {
        let mut sql = String::from(
            "SELECT iid, source_id, title, link, date_ms, fetched_date_ms, thumb, content, \
                    snippet, creator, has_read, starred, hidden, notify, service_ref, guid \
             FROM items WHERE hidden = ?",
        );
        if source_id.is_some() {
            sql.push_str(" AND source_id = ?");
        }
        if group_id.is_some() {
            sql.push_str(" AND source_id IN (SELECT sid FROM sources WHERE group_id = ?)");
        }
        if has_read.is_some() {
            sql.push_str(" AND has_read = ?");
        }
        if starred.is_some() {
            sql.push_str(" AND starred = ?");
        }
        sql.push_str(" ORDER BY date_ms DESC, iid DESC LIMIT ? OFFSET ?");

        let mut q = sqlx::query_as::<_, Item>(&sql).bind(hidden);
        if let Some(v) = source_id {
            q = q.bind(v);
        }
        if let Some(v) = group_id {
            q = q.bind(v);
        }
        if let Some(v) = has_read {
            q = q.bind(v);
        }
        if let Some(v) = starred {
            q = q.bind(v);
        }
        q.bind(limit).bind(offset).fetch_all(pool).await
    }

    // Fetch items by an explicit set of iids (the frozen daily-digest list).
    // The row order is NOT constrained — SQLite returns `IN (...)` matches in
    // arbitrary order — so the caller reorders by its stored iid sequence. Rows
    // for iids that no longer exist (e.g. a deleted source) are simply absent.
    pub async fn digest_candidates(pool: &SqlitePool) -> sqlx::Result<Vec<DigestCandidate>> {
        // Deliberately no LIMIT: a newest-N cut would keep older unread items of
        // slow-moving groups out of the digest entirely.
        sqlx::query_as(
            "SELECT iid, source_id, date_ms, notify FROM items \
             WHERE has_read = 0 AND hidden = 0",
        )
        .fetch_all(pool)
        .await
    }

    pub async fn list_by_ids(pool: &SqlitePool, ids: &[i64]) -> sqlx::Result<Vec<Item>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = std::iter::repeat("?")
            .take(ids.len())
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT iid, source_id, title, link, date_ms, fetched_date_ms, thumb, content, \
                    snippet, creator, has_read, starred, hidden, notify, service_ref, guid \
             FROM items WHERE iid IN ({placeholders})"
        );
        let mut q = sqlx::query_as::<_, Item>(&sql);
        for id in ids {
            q = q.bind(id);
        }
        q.fetch_all(pool).await
    }

    pub async fn search(
        pool: &SqlitePool,
        query: &str,
        source_id: Option<i64>,
        // See list(): restrict to a whole group's sources; independent of source_id.
        group_id: Option<i64>,
        has_read: Option<bool>,
        starred: Option<bool>,
        // See list(): false → exclude hidden, true → search within the Hidden bin.
        hidden: bool,
        limit: i64,
        offset: i64,
    ) -> sqlx::Result<Vec<Item>> {
        // Escape LIKE metachars in user input. Backslash must come first.
        let escaped = query
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let pattern = format!("%{}%", escaped);

        let mut sql = String::from(
            "SELECT iid, source_id, title, link, date_ms, fetched_date_ms, thumb, content, \
                    snippet, creator, has_read, starred, hidden, notify, service_ref, guid \
             FROM items \
             WHERE hidden = ? AND (title LIKE ? ESCAPE '\\' OR snippet LIKE ? ESCAPE '\\')",
        );
        if source_id.is_some() {
            sql.push_str(" AND source_id = ?");
        }
        if group_id.is_some() {
            sql.push_str(" AND source_id IN (SELECT sid FROM sources WHERE group_id = ?)");
        }
        if has_read.is_some() {
            sql.push_str(" AND has_read = ?");
        }
        if starred.is_some() {
            sql.push_str(" AND starred = ?");
        }
        sql.push_str(" ORDER BY date_ms DESC, iid DESC LIMIT ? OFFSET ?");

        let mut q = sqlx::query_as::<_, Item>(&sql)
            .bind(hidden)
            .bind(pattern.clone())
            .bind(pattern);
        if let Some(v) = source_id {
            q = q.bind(v);
        }
        if let Some(v) = group_id {
            q = q.bind(v);
        }
        if let Some(v) = has_read {
            q = q.bind(v);
        }
        if let Some(v) = starred {
            q = q.bind(v);
        }
        q.bind(limit).bind(offset).fetch_all(pool).await
    }

    pub async fn insert_many(pool: &SqlitePool, items: Vec<NewItem>) -> sqlx::Result<u64> {
        if items.is_empty() {
            return Ok(0);
        }
        let fetched = now_ms();
        let mut tx = pool.begin().await?;
        let mut inserted = 0u64;
        for it in items {
            let res = sqlx::query(
                "INSERT INTO items \
                    (source_id, title, link, date_ms, fetched_date_ms, thumb, content, snippet, creator, guid, \
                     has_read, starred, hidden, notify) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(it.source_id)
            .bind(&it.title)
            .bind(&it.link)
            .bind(it.date_ms)
            .bind(fetched)
            .bind(&it.thumb)
            .bind(it.content.unwrap_or_default())
            .bind(it.snippet.unwrap_or_default())
            .bind(&it.creator)
            .bind(&it.guid)
            .bind(it.has_read)
            .bind(it.starred)
            .bind(it.hidden)
            .bind(it.notify)
            .execute(&mut *tx)
            .await?;
            inserted += res.rows_affected();
        }
        tx.commit().await?;
        Ok(inserted)
    }

    // Sync (syncItems): local items backed by a service, restricted to the
    // states that can diverge from the server — locally unread OR locally
    // starred. Mirrors the original's reconcile query. Returns (service_ref,
    // has_read, starred); service_ref is guaranteed non-null by the filter.
    pub async fn list_synced_read_star(
        pool: &SqlitePool,
    ) -> sqlx::Result<Vec<(String, bool, bool)>> {
        sqlx::query_as::<_, (String, bool, bool)>(
            "SELECT service_ref, has_read, starred FROM items \
             WHERE service_ref IS NOT NULL AND (has_read = 0 OR starred = 1)",
        )
        .fetch_all(pool)
        .await
    }

    // Sync (syncItems): force an item's read state to match the server, keyed by
    // its service_ref. No-ops when the ref isn't present locally.
    pub async fn set_read_by_service_ref_in_tx(
        tx: &mut sqlx::SqliteConnection,
        service_ref: &str,
        has_read: bool,
    ) -> sqlx::Result<u64> {
        let res = sqlx::query("UPDATE items SET has_read = ? WHERE service_ref = ?")
            .bind(has_read)
            .bind(service_ref)
            .execute(&mut *tx)
            .await?;
        Ok(res.rows_affected())
    }

    // Sync (syncItems): force an item's star state to match the server, keyed by
    // its service_ref.
    pub async fn set_starred_by_service_ref_in_tx(
        tx: &mut sqlx::SqliteConnection,
        service_ref: &str,
        starred: bool,
    ) -> sqlx::Result<u64> {
        let res = sqlx::query("UPDATE items SET starred = ? WHERE service_ref = ?")
            .bind(starred)
            .bind(service_ref)
            .execute(&mut *tx)
            .await?;
        Ok(res.rows_affected())
    }

    pub async fn mark_read(pool: &SqlitePool, iid: i64, has_read: bool) -> sqlx::Result<()> {
        sqlx::query("UPDATE items SET has_read = ? WHERE iid = ?")
            .bind(has_read)
            .bind(iid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_starred(pool: &SqlitePool, iid: i64, starred: bool) -> sqlx::Result<()> {
        sqlx::query("UPDATE items SET starred = ? WHERE iid = ?")
            .bind(starred)
            .bind(iid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn set_hidden(pool: &SqlitePool, iid: i64, hidden: bool) -> sqlx::Result<()> {
        sqlx::query("UPDATE items SET hidden = ? WHERE iid = ?")
            .bind(hidden)
            .bind(iid)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn unread_counts(pool: &SqlitePool) -> sqlx::Result<Vec<UnreadCount>> {
        sqlx::query_as(
            "SELECT source_id, COUNT(*) AS count FROM items \
             WHERE has_read = 0 AND hidden = 0 GROUP BY source_id",
        )
        .fetch_all(pool)
        .await
    }

    /// Items missing a thumbnail that still have content to scan. Used by the
    /// one-shot thumb backfill. `content`/`link` are NOT NULL in the schema, so
    /// the tuple has no Option fields. Column order MUST stay (iid, content,
    /// link) to match the tuple decode and the caller's destructure.
    pub async fn list_thumbless(pool: &SqlitePool) -> sqlx::Result<Vec<(i64, String, String)>> {
        sqlx::query_as::<_, (i64, String, String)>(
            "SELECT iid, content, link FROM items \
             WHERE (thumb IS NULL OR thumb = '') AND content <> ''",
        )
        .fetch_all(pool)
        .await
    }

    /// Apply computed thumbs to existing rows in one tx. `thumb` is unindexed,
    /// so a plain UPDATE touches no unique constraint. Mirrors the loop-in-tx
    /// shape of `insert_dedup_in_tx`.
    pub async fn update_thumbs_in_tx(
        tx: &mut sqlx::SqliteConnection,
        updates: &[(i64, String)],
    ) -> sqlx::Result<u64> {
        let mut updated = 0u64;
        for (iid, thumb) in updates {
            let res = sqlx::query("UPDATE items SET thumb = ? WHERE iid = ?")
                .bind(thumb)
                .bind(iid)
                .execute(&mut *tx)
                .await?;
            updated += res.rows_affected();
        }
        Ok(updated)
    }

    pub async fn insert_dedup_in_tx(
        tx: &mut sqlx::SqliteConnection,
        items: &[NewItem],
    ) -> sqlx::Result<(u64, u64, Vec<bool>)> {
        if items.is_empty() {
            return Ok((0, 0, Vec::new()));
        }
        let fetched = now_ms();
        let mut inserted = 0u64;
        let mut mask = Vec::with_capacity(items.len());
        // INSERT OR IGNORE because we have two unique indexes — (source_id, link)
        // unconditional, and (source_id, guid) partial. ON CONFLICT(target) only
        // accepts one target; OR IGNORE catches either conflict and skips.
        for it in items {
            let res = sqlx::query(
                "INSERT OR IGNORE INTO items \
                    (source_id, title, link, date_ms, fetched_date_ms, thumb, content, snippet, creator, guid, \
                     has_read, starred, hidden, notify, service_ref) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(it.source_id)
            .bind(&it.title)
            .bind(&it.link)
            .bind(it.date_ms)
            .bind(fetched)
            .bind(&it.thumb)
            .bind(it.content.clone().unwrap_or_default())
            .bind(it.snippet.clone().unwrap_or_default())
            .bind(&it.creator)
            .bind(&it.guid)
            .bind(it.has_read)
            .bind(it.starred)
            .bind(it.hidden)
            .bind(it.notify)
            .bind(&it.service_ref)
            .execute(&mut *tx)
            .await?;
            let was_inserted = res.rows_affected() == 1;
            mask.push(was_inserted);
            if was_inserted {
                inserted += 1;
            }
        }
        let skipped = items.len() as u64 - inserted;
        Ok((inserted, skipped, mask))
    }
}

pub mod downvotes {
    use super::*;

    // Mark or unmark one article. Marking twice keeps the first timestamp, so an
    // article counts once. Returns false if the item doesn't exist.
    pub async fn set(
        pool: &SqlitePool,
        iid: i64,
        downvoted: bool,
        now_ms: i64,
    ) -> sqlx::Result<bool> {
        let key: Option<(i64, String)> =
            sqlx::query_as("SELECT source_id, link FROM items WHERE iid = ?")
                .bind(iid)
                .fetch_optional(pool)
                .await?;
        let Some((source_id, link)) = key else {
            return Ok(false);
        };
        let sql = if downvoted {
            "INSERT OR IGNORE INTO source_downvotes (source_id, item_link, created_ms) \
             VALUES (?, ?, ?)"
        } else {
            "DELETE FROM source_downvotes WHERE source_id = ? AND item_link = ?"
        };
        let mut q = sqlx::query(sql).bind(source_id).bind(link);
        if downvoted {
            q = q.bind(now_ms);
        }
        q.execute(pool).await?;
        Ok(true)
    }

    // Which of these items are currently downvoted.
    pub async fn marked(pool: &SqlitePool, ids: &[i64]) -> sqlx::Result<Vec<i64>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["?"; ids.len()].join(", ");
        let sql = format!(
            "SELECT i.iid FROM items i \
             JOIN source_downvotes d ON d.source_id = i.source_id AND d.item_link = i.link \
             WHERE i.iid IN ({placeholders})"
        );
        let mut q = sqlx::query_scalar::<_, i64>(&sql);
        for id in ids {
            q = q.bind(id);
        }
        q.fetch_all(pool).await
    }

    // Downvotes per source cast at or after `since_ms`, most downvoted first.
    pub async fn stats(pool: &SqlitePool, since_ms: i64) -> sqlx::Result<Vec<DownvoteStat>> {
        sqlx::query_as(
            "SELECT s.sid AS source_id, s.name AS source_name, g.name AS group_name, \
                    COUNT(*) AS count \
             FROM source_downvotes d \
             JOIN sources s ON s.sid = d.source_id \
             LEFT JOIN groups g ON g.gid = s.group_id \
             WHERE d.created_ms >= ? \
             GROUP BY s.sid \
             ORDER BY count DESC, s.name COLLATE NOCASE, s.sid",
        )
        .bind(since_ms)
        .fetch_all(pool)
        .await
    }
}
