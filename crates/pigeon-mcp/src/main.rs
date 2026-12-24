//! Server binary — one store handle, two transports.

use std::sync::{Arc, OnceLock};

use anyhow::Context;
use pigeon_db::Db;
use pigeon_mcp::Pigeon;
use rmcp::{
    transport::{
        stdio,
        streamable_http_server::{
            session::local::LocalSessionManager, StreamableHttpService,
            StreamableHttpServerConfig,
        },
    },
    ServiceExt,
};

/// The store every request handler clones from. Installed before serving
/// because the Streamable HTTP factory closure runs per request and must
/// not reopen the file.
static SHARED_DB: OnceLock<Arc<Db>> = OnceLock::new();

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let db = Arc::new(Db::open_default().context("opening store")?);
    let _ = SHARED_DB.set(Arc::clone(&db));

    if std::env::args().any(|a| a == "--stdio") {
        let service = Pigeon::new(db).serve(stdio()).await.context("stdio serve")?;
        service.waiting().await.context("stdio waiting")?;
        return Ok(());
    }

    let addr =
        std::env::var("PIGEON_MCP_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".to_string());

    let service = StreamableHttpService::new(
        || {
            let db = SHARED_DB
                .get()
                .expect("shared db installed before serving")
                .clone();
            Ok(Pigeon::new(db))
        },
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default(),
    );

    let router = axum::Router::new().route_service("/mcp", service);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("binding {addr}"))?;
    eprintln!("open-pigeon MCP (streamable http) on http://{addr}/mcp");
    axum::serve(listener, router).await.context("axum serve")?;
    Ok(())
}
