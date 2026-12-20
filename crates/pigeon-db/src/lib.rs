//! SQLite persistence for webhook configuration — `webhooks` and
//! `webhook_provider_types`, audit columns included.
//!
//! Schema changes ship as refinery migrations in `migrations/`
//! (`V{n}__{slug}.sql`). Connections always run with foreign keys on;
//! the schema itself enforces provider validity through the FK on
//! `webhooks.webhook_provider_type_id`.

use rusqlite::Connection;

refinery::embed_migrations!("migrations");

/// Open (or create) the database at `path` with foreign keys enabled.
///
/// `PRAGMA foreign_keys` is per-connection, so it is set here on every
/// connection rather than in a migration.
pub fn connect(path: &str) -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

/// Apply all pending migrations. Safe to call on every startup —
/// refinery skips migrations already recorded in its history table.
pub fn migrate(conn: &mut Connection) -> Result<(), refinery::Error> {
    migrations::runner().run(conn)?;
    Ok(())
}
