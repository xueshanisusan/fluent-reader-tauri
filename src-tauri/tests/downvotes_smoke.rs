use fluent_reader_lib::db;
use fluent_reader_lib::models::{NewItem, NewSource};
use fluent_reader_lib::repo;
use sqlx::SqlitePool;

async fn source(pool: &SqlitePool, name: &str) -> i64 {
    repo::sources::create(
        pool,
        NewSource {
            url: format!("https://example.com/{name}.xml"),
            name: name.into(),
            icon_url: None,
            group_id: None,
            open_target: None,
            fetch_frequency: None,
            text_dir: None,
        },
    )
    .await
    .unwrap()
    .sid
}

async fn item(pool: &SqlitePool, sid: i64, n: i64) -> i64 {
    let link = format!("https://example.com/{sid}/{n}");
    repo::items::insert_many(
        pool,
        vec![NewItem {
            source_id: sid,
            title: format!("item {n}"),
            link: link.clone(),
            date_ms: n,
            ..Default::default()
        }],
    )
    .await
    .unwrap();
    sqlx::query_scalar("SELECT iid FROM items WHERE link = ?")
        .bind(link)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn counts(pool: &SqlitePool, since_ms: i64) -> Vec<(i64, i64)> {
    repo::downvotes::stats(pool, since_ms)
        .await
        .unwrap()
        .into_iter()
        .map(|s| (s.source_id, s.count))
        .collect()
}

#[tokio::test]
async fn downvotes_count_once_per_article_and_can_be_undone() {
    let pool = db::open_memory().await.unwrap();
    let a = source(&pool, "a").await;
    let b = source(&pool, "b").await;
    let a1 = item(&pool, a, 1).await;
    let b1 = item(&pool, b, 1).await;
    let b2 = item(&pool, b, 2).await;

    for iid in [a1, b1, b2] {
        assert!(repo::downvotes::set(&pool, iid, true, 100).await.unwrap());
    }
    // A repeat neither double-counts nor refreshes the timestamp.
    repo::downvotes::set(&pool, a1, true, 900).await.unwrap();
    assert_eq!(counts(&pool, 0).await, vec![(b, 2), (a, 1)]);
    assert_eq!(counts(&pool, 500).await, vec![], "window excludes older votes");

    repo::downvotes::set(&pool, b1, false, 200).await.unwrap();
    assert_eq!(
        repo::downvotes::marked(&pool, &[a1, b1, b2]).await.unwrap().len(),
        2
    );
    assert!(!repo::downvotes::set(&pool, 9999, true, 1).await.unwrap());
}

#[tokio::test]
async fn downvotes_survive_item_refetch_but_not_source_removal() {
    let pool = db::open_memory().await.unwrap();
    let a = source(&pool, "a").await;
    let a1 = item(&pool, a, 1).await;
    repo::downvotes::set(&pool, a1, true, 100).await.unwrap();

    // What sync adoption does: drop the source's items, then fetch them again.
    sqlx::query("DELETE FROM items WHERE source_id = ?")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
    let again = item(&pool, a, 1).await;
    assert_eq!(
        repo::downvotes::marked(&pool, &[again]).await.unwrap(),
        vec![again]
    );

    repo::sources::delete(&pool, a).await.unwrap();
    assert_eq!(counts(&pool, 0).await, vec![]);
}
