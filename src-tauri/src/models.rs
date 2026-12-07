use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub gid: i64,
    pub name: String,
    pub expanded: bool,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub sid: i64,
    pub url: String,
    pub icon_url: Option<String>,
    pub name: String,
    pub open_target: i64,
    pub last_fetched_ms: i64,
    pub service_ref: Option<String>,
    pub fetch_frequency: i64,
    pub text_dir: i64,
    pub hidden: bool,
    pub group_id: Option<i64>,
    pub position: i64,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SourceRule {
    pub rid: i64,
    pub source_id: i64,
    pub position: i64,
    pub filter_type_mask: i64,
    pub filter_search: String,
    pub filter_match: bool,
    pub action_read: Option<i64>,
    pub action_star: Option<i64>,
    pub action_hide: Option<i64>,
    pub action_notify: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub iid: i64,
    pub source_id: i64,
    pub title: String,
    pub link: String,
    pub date_ms: i64,
    pub fetched_date_ms: i64,
    pub thumb: Option<String>,
    pub content: String,
    pub snippet: String,
    pub creator: Option<String>,
    pub has_read: bool,
    pub starred: bool,
    pub hidden: bool,
    pub notify: bool,
    pub service_ref: Option<String>,
    pub guid: Option<String>,
}

// The only item fields the daily digest's selection looks at. Kept narrow so
// every unread article can be considered without shipping its body over IPC.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DigestCandidate {
    pub iid: i64,
    pub source_id: i64,
    pub date_ms: i64,
    pub notify: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSource {
    pub url: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub group_id: Option<i64>,
    pub open_target: Option<i64>,
    pub fetch_frequency: Option<i64>,
    pub text_dir: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewItem {
    pub source_id: i64,
    pub title: String,
    pub link: String,
    pub date_ms: i64,
    pub thumb: Option<String>,
    pub content: Option<String>,
    pub snippet: Option<String>,
    pub creator: Option<String>,
    #[serde(default)]
    pub guid: Option<String>,
    // Remote service item id (Fever etc.), mirrored to items.service_ref. None
    // for plain RSS-ingested items.
    #[serde(default)]
    pub service_ref: Option<String>,
    #[serde(default)]
    pub has_read: bool,
    #[serde(default)]
    pub starred: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub notify: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewRule {
    pub source_id: i64,
    pub position: i64,
    pub filter_type_mask: i64,
    pub filter_search: String,
    pub filter_match: bool,
    pub action_read: Option<i64>,
    pub action_star: Option<i64>,
    pub action_hide: Option<i64>,
    pub action_notify: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RulePatch {
    pub position: i64,
    pub filter_type_mask: i64,
    pub filter_search: String,
    pub filter_match: bool,
    pub action_read: Option<i64>,
    pub action_star: Option<i64>,
    pub action_hide: Option<i64>,
    pub action_notify: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UnreadCount {
    pub source_id: i64,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum IngestionOutcome {
    NotModified {
        #[serde(rename = "finalUrl")]
        final_url: String,
    },
    Updated {
        inserted: u64,
        skipped: u64,
        #[serde(rename = "finalUrl")]
        final_url: String,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum IngestionError {
    Network { message: String },
    Parse { message: String },
    Db { message: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SearchError {
    Db { message: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HideError {
    Db { message: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DigestError {
    Db { message: String },
}

#[derive(Debug, Clone, Serialize, thiserror::Error)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DownvoteError {
    #[error("db: {message}")]
    Db { message: String },
    #[error("item {iid} not found")]
    ItemNotFound { iid: i64 },
}

// One row of the downvote tally.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct DownvoteStat {
    pub source_id: i64,
    pub source_name: String,
    pub group_name: Option<String>,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TranslationError {
    // Transport-level failure (server unreachable / timeout / non-2xx). Surfaced
    // to the user — the article stays untranslated. Distinct from content
    // failures, which fall back to keeping the original text per segment.
    Network { message: String },
    // The provider replied but we couldn't parse a usable translation out of it.
    Parse { message: String },
    // Missing/invalid config (no endpoint, model, or target language).
    Config { message: String },
}

// Local translation-model management (Phase 2a). Downloading a curated GGUF,
// importing a local one, and verifying it on disk.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ModelError {
    // Unknown catalog id, or a source file that isn't there.
    NotFound { message: String },
    // Not enough free disk space to hold the download.
    Disk { message: String },
    // Transport/HTTP failure while fetching the model, or a concurrent download.
    Download { message: String },
    // sha256 of the finished file didn't match the catalog's expected hash.
    Verify { message: String },
    // Filesystem / serialization failure (create dir, write manifest, copy, …).
    Io { message: String },
}

// Lifecycle of the app-managed llama.cpp `server` sidecar.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RuntimeError {
    // No local model installed, or the llama-server binary is missing.
    NotInstalled { message: String },
    // Failed to spawn the sidecar (binary missing, exited immediately, …).
    Spawn { message: String },
    // Spawned but never reported healthy within the timeout.
    Health { message: String },
    // Couldn't reserve a local port for the sidecar.
    Port { message: String },
    // No pinned llama-server build for this OS/arch.
    Unsupported { message: String },
    // Not enough free disk space to hold the llama-server download.
    Disk { message: String },
    // Transport/HTTP failure while fetching llama-server, or a concurrent download.
    Download { message: String },
    // sha256 of the downloaded archive didn't match the pinned target's, or the
    // extracted archive didn't contain a llama-server binary.
    Verify { message: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackfillSummary {
    pub scanned: u64,
    pub updated: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredFeed {
    pub url: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DiscoveryError {
    Network { message: String },
    NotFound { message: String },
}
