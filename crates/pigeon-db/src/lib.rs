//! SQLite persistence for webhook configuration — `webhooks` and
//! `webhook_provider_types`, audit columns included.
//!
//! Schema changes ship as refinery migrations in `migrations/`
//! (`V{n}__{slug}.sql`). Connections always run with foreign keys on;
//! the schema itself enforces provider validity through the FK on
//! `webhooks.webhook_provider_type_id`.
//!
//! [`Db`] is the shared handle the MCP tools read through: one connection
//! behind a mutex, queries exposed as typed rows. Tool formatting and
//! HTTP concerns stay in `pigeon-mcp`.

use std::sync::Mutex;

use rusqlite::Connection;
use serde::Serialize;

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

/// Everything that can go wrong opening or reading the store.
#[derive(Debug)]
pub enum DbError {
    Sql(rusqlite::Error),
    Migration(refinery::Error),
    /// A panicking thread left the connection mutex poisoned; the store
    /// is in an unknown state and must not be read through.
    Locked,
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbError::Sql(e) => write!(f, "database error: {e}"),
            DbError::Migration(e) => write!(f, "migration error: {e}"),
            DbError::Locked => write!(f, "database handle is locked (a previous operation panicked)"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(e: rusqlite::Error) -> Self {
        DbError::Sql(e)
    }
}

impl From<refinery::Error> for DbError {
    fn from(e: refinery::Error) -> Self {
        DbError::Migration(e)
    }
}

/// One row of `webhook_provider_types`: the machine code and display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProviderRow {
    pub code: String,
    pub name: String,
}

/// One row of `webhooks` joined to its provider type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WebhookRow {
    pub id: i64,
    pub url: String,
    pub provider_code: String,
    pub provider_name: String,
}

/// The store: one migrated connection behind a mutex, shared by every
/// tool handler through an `Arc`.
pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    /// Open `path`, run pending migrations, return the shared handle.
    pub fn open(path: &str) -> Result<Db, DbError> {
        let mut conn = connect(path)?;
        migrate(&mut conn)?;
        Ok(Db {
            conn: Mutex::new(conn),
        })
    }

    /// Open the store named by `OPENPIGEON_DB`, defaulting to
    /// `pigeon.db` in the working directory.
    pub fn open_default() -> Result<Db, DbError> {
        let path =
            std::env::var("OPENPIGEON_DB").unwrap_or_else(|_| "pigeon.db".to_string());
        Self::open(&path)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, DbError> {
        self.conn.lock().map_err(|_| DbError::Locked)
    }

    /// Every seeded provider type, ordered by code.
    pub fn list_providers(&self) -> Result<Vec<ProviderRow>, DbError> {
        let conn = self.lock()?;
        let mut stmt =
            conn.prepare("SELECT code, name FROM webhook_provider_types ORDER BY code")?;
        let rows = stmt
            .query_map([], |r| {
                Ok(ProviderRow {
                    code: r.get(0)?,
                    name: r.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Every configured webhook with its provider joined in, ordered by id.
    pub fn list_webhooks(&self) -> Result<Vec<WebhookRow>, DbError> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT w.id, w.url, p.code, p.name
               FROM webhooks w
               JOIN webhook_provider_types p ON p.id = w.webhook_provider_type_id
              ORDER BY w.id",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(WebhookRow {
                    id: r.get(0)?,
                    url: r.get(1)?,
                    provider_code: r.get(2)?,
                    provider_name: r.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}
