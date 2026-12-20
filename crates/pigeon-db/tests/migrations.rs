//! Migration + schema guarantees: fresh apply, idempotent re-run,
//! discord seed, FK enforcement, UNIQUE url enforcement.

use pigeon_db::connect;
use rusqlite::params;

fn fresh_db() -> rusqlite::Connection {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("test.db");
    let path = path.to_str().unwrap().to_string();
    // Keep the tempdir alive for the test by leaking it — SQLite holds
    // the file open, and the connection outlives the dir otherwise.
    std::mem::forget(dir);
    let mut conn = connect(&path).expect("connect");
    pigeon_db::migrate(&mut conn).expect("migrate");
    conn
}

#[test]
fn fresh_apply_creates_schema_and_seed() {
    let conn = fresh_db();
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM webhook_provider_types WHERE code = 'discord'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1, "discord provider seeded exactly once");

    let tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('webhooks','webhook_provider_types')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(tables, 2);
}

#[test]
fn rerun_is_noop() {
    let mut conn = fresh_db();
    // Second run must succeed and not re-seed.
    pigeon_db::migrate(&mut conn).expect("second migrate");
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM webhook_provider_types WHERE code = 'discord'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1, "re-running migrations must not duplicate the seed");
}

#[test]
fn fk_rejects_unknown_provider() {
    let conn = fresh_db();
    let err = conn.execute(
        "INSERT INTO webhooks (url, webhook_provider_type_id, created_at, created_by, updated_at, updated_by)
         VALUES ('https://example.invalid/hook', 9999, '2026-12-20T00:00:00Z', 'test', '2026-12-20T00:00:00Z', 'test')",
        params![],
    );
    assert!(err.is_err(), "FK must reject a webhook pointing at a missing provider");
}

#[test]
fn unique_url_rejects_duplicates() {
    let conn = fresh_db();
    let insert = |url: &str| {
        conn.execute(
            "INSERT INTO webhooks (url, webhook_provider_type_id, created_at, created_by, updated_at, updated_by)
             VALUES (?1, 1, '2026-12-20T00:00:00Z', 'test', '2026-12-20T00:00:00Z', 'test')",
            params![url],
        )
    };
    insert("https://discord.example/api/webhooks/abc").unwrap();
    let dup = insert("https://discord.example/api/webhooks/abc");
    assert!(dup.is_err(), "UNIQUE must reject a duplicate url");
}
