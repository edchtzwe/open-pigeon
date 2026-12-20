//! The MCP server surface — tools, transport, and the binary that serves them.
//!
//! Streamable HTTP at `/mcp` (the `PIGEON_MCP_ADDR` default is
//! `127.0.0.1:8787`), plus a stdio mode (`--stdio`) for clients that
//! launch the binary themselves. The store is opened once and shared by
//! every request through an `Arc<Db>`.

use std::sync::Arc;

use pigeon_db::Db;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::ServerConfig, schemars, tool, tool_handler, tool_router, ServerHandler,
};
use serde::Deserialize;

/// No-argument list tools share one empty schema.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListArgs {}

#[derive(Clone)]
pub struct Pigeon {
    db: Arc<Db>,
    tools: ToolRouter<Self>,
}

#[tool_router]
impl Pigeon {
    pub fn new(db: Arc<Db>) -> Self {
        Self {
            db,
            tools: Self::tool_router(),
        }
    }

    /// Returns every supported provider type: `code` and `name`.
    #[tool(description = "Returns every supported provider type: `code` and `name`.
Call this before `add_webhook` or `test_webhook` for valid `provider_code` values —
this tool is the single source of truth; descriptions never list providers themselves.")]
    fn list_webhook_providers(
        &self,
        Parameters(_args): Parameters<ListArgs>,
    ) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        let rows = match self.db.list_providers() {
            Ok(rows) => rows,
            Err(e) => {
                return Ok(rmcp::model::CallToolResult::error(vec![
                    rmcp::model::ContentBlock::text(format!(
                        "list_webhook_providers failed: {e}"
                    )),
                ]));
            }
        };
        text_result(&rows)
    }

    /// Returns every configured webhook: `id`, `url`, and its provider.
    #[tool(description = "Returns every configured webhook: `id`, `url`, `provider_code`, `provider_name`. The `id` is what `send_file` and history tools reference.")]
    fn list_webhooks(
        &self,
        Parameters(_args): Parameters<ListArgs>,
    ) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        let rows = match self.db.list_webhooks() {
            Ok(rows) => rows,
            Err(e) => {
                return Ok(rmcp::model::CallToolResult::error(vec![
                    rmcp::model::ContentBlock::text(format!("list_webhooks failed: {e}")),
                ]));
            }
        };
        text_result(&rows)
    }
}

/// Row sets travel as one JSON text block; tool errors are tool-level
/// (the caller must see them), never protocol errors.
fn text_result<T: serde::Serialize>(
    rows: &[T],
) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
    match serde_json::to_string(rows) {
        Ok(json) => Ok(rmcp::model::CallToolResult::success(vec![
            rmcp::model::ContentBlock::text(json),
        ])),
        Err(e) => Ok(rmcp::model::CallToolResult::error(vec![
            rmcp::model::ContentBlock::text(format!("serializing result failed: {e}")),
        ])),
    }
}

#[tool_handler(router = self.tools)]
impl ServerHandler for Pigeon {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            rmcp::model::ServerCapabilities::builder()
                .enable_tools()
                .build(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn router_exposes_the_two_list_tools() {
        let router = Pigeon::tool_router();
        let names: Vec<String> = router
            .list_all()
            .into_iter()
            .map(|t| t.name.to_string())
            .collect();
        assert!(names.contains(&"list_webhook_providers".to_string()));
        assert!(names.contains(&"list_webhooks".to_string()));
        assert_eq!(names.len(), 2, "only the two list tools so far: {names:?}");
    }

    #[test]
    fn descriptions_do_not_bake_in_provider_lists() {
        let router = Pigeon::tool_router();
        for tool in router.list_all() {
            let desc = tool.description.clone().unwrap_or_default();
            assert!(
                !desc.to_lowercase().contains("discord") && !desc.to_lowercase().contains("ntfy"),
                "tool {} lists providers inline — point at list_webhook_providers instead",
                tool.name
            );
        }
    }
}
