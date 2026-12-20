//! Query surface: seeded providers, empty and populated webhook lists,
//! provider join on every row.

use pigeon_db::{connect, migrate, Db, ProviderRow, WebhookRow};
use rusqlite::params;

fn temp_db() -> (tempfile::TempDir, Db) {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("test.db");
    let path = path.to_str().expect("utf8 path").to_string();
    let db = Db::open(&path).expect("open+migrate");
    (dir, db)
}

#[test]
fn list_providers_returns_seed() {
    let (_dir, db) = temp_db();
    let rows = db.list_providers().expect("list");
    assert_eq!(
        rows,
        vec![ProviderRow {
            code: "discord".into(),
            name: "Discord".into(),
        }]
    );
}

#[test]
fn list_webhooks_empty_on_fresh_store() {
    let (_dir, db) = temp_db();
    assert!(db.list_webhooks().expect("list").is_empty());
}

#[test]
fn list_webhooks_joins_provider() {
    let (_dir, db) = temp_db();
    // Db holds the only handle, so write the row through a second connection
    // on the same file (same TempDir path), then read through Db.
    let path = _dir.path().join("test.db");
    let mut conn = connect(path.to_str().expect("utf8 path")).expect("conn");
    conn.execute(
        "INSERT INTO webhooks (url, webhook_provider_type_id, created_at, created_by, updated_at, updated_by)
         VALUES ('https://discord.example/api/webhooks/abc', 1, '2026-12-20T00:00:00Z', 'test', '2026-12-20T00:00:00Z', 'test')",
        params![],
    )
    .expect("insert");
    migrate(&mut conn).expect("migrate no-op");
    drop(conn);

    let rows = db.list_webhooks().expect("list");
    assert_eq!(
        rows,
        vec![WebhookRow {
            id: 1,
            url: "https://discord.example/api/webhooks/abc".into(),
            provider_code: "discord".into(),
            provider_name: "Discord".into(),
        }]
    );
}

#[test]
fn db_error_display_is_actionable() {
    use std::fmt::Write;
    let mut s = String::new();
    write!(s, "{}", pigeon_db::DbError::Locked).expect("fmt");
    assert!(s.contains("locked"));
    write!(s, "{}", pigeon_db::DbError::Sql(rusqlite::Error::InvalidParameterName("x".into()))).expect("fmt");
    assert!(s.contains("database error"));
}
