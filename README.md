# open-pigeon

> Coo... Coo... 🐦

An **MCP server colocated with an agent** — it runs *inside* the agent's container, reachable over localhost / the container-internal network. It sends files to the outside world via webhooks (Discord first), and keeps a searchable history of everything it has sent.

**Status: design recorded, not yet implemented.** This README is the source of truth for the build. Do not trust session memory — read this file.

---

## What this is

An agent running in a Podman container needs to hand files to the user — a log, a screenshot, a generated artifact. open-pigeon is the MCP server that lives **in the same container**, so the agent just hands it a filepath it already has access to. No shared volumes, no network hops — the file path is already valid on the same filesystem.

```
┌─────────────────────────────── Podman container ───────────────────────────────┐
│                                                                               │
│   agent                              open-pigeon (MCP server)                  │
│          │                                │                                   │
│          │  MCP over localhost             │                                   │
│          ├──────────────────────────────►  ├── SQLite (webhooks, types, …)    │
│          │  send_file(filepath, id)        ├── Elasticsearch (send history)   │
│          │                                └── outbound HTTPS → webhook target │
│                                                                               │
└───────────────────────────────────────────────────────────────────────────────┘
                                                       │
                                                       ▼
                                             Discord / ntfy.sh / Telegram / …
```

- **Transport:** MCP server on localhost inside the container (streamable HTTP).
- **Storage:** SQLite for configuration and webhook definitions.
- **Search:** a separate Elasticsearch service indexing every file sent, powering `send_history_search`.

---

## Written in Rust

open-pigeon is a Rust cargo workspace whose crate layout mirrors the domain boundaries above:

- **`pigeon-mcp`** — the MCP server: tools, transport, and the serving binary.
- **`pigeon-db`** — SQLite persistence for webhook configuration.
- **`pigeon-providers`** — webhook providers: one enum, one trait implementation per provider.
- **`pigeon-history`** — the Elasticsearch-backed send history.

The MCP surface is served over streamable HTTP on localhost, built on the official MCP SDK for Rust.

---

## Data model (SQLite)

### `webhook_provider_types`

The catalogue of supported webhook providers.

| column | type | notes |
| :--- | :--- | :--- |
| `id` | INTEGER PK | |
| `code` | TEXT UNIQUE | machine code, e.g. `discord`, `ntfy`, `telegram`, `whatsapp` |
| `name` | TEXT | display name, e.g. `Discord` |
| `created_at` / `created_by` | | audit fields |
| `updated_at` / `updated_by` | | audit fields |

Seed rows: `discord` first, then `ntfy` — others (`telegram`, `whatsapp`, …) later.

### `webhooks`

A configured webhook endpoint (one row per channel the agent may post to).

| column | type | notes |
| :--- | :--- | :--- |
| `id` | INTEGER PK | referenced by MCP tool calls |
| `url` | TEXT | the webhook URL (Discord webhook URL, ntfy topic URL, …) |
| `webhook_provider_type_id` | INTEGER FK → `webhook_provider_types.id` | |
| `created_at` / `created_by` | | audit fields |
| `updated_at` / `updated_by` | | audit fields |

---

## MCP tools

### `list_webhooks`

Returns every configured webhook.

| field | source |
| :--- | :--- |
| webhook id | `webhooks.id` |
| webhook type name | `webhook_provider_types.name` |
| url | `webhooks.url` |

### `send_file`

Sends a file through a webhook.

| parameter | notes |
| :--- | :--- |
| `filepath` | must be a path **accessible to the agent** (same container filesystem) |
| `webhook_id` | FK into `webhooks` |

On success the filepath is recorded for history (see below).

### `send_history`

Lists all files sent, ordered by recency (newest first).

| rule | value |
| :--- | :--- |
| default page size | **25** rows |
| maximum page size | **500** rows |
| pagination | `offset` |

### `send_history_search`

Same paging rules as `send_history`, but the result set is filtered by an **Elasticsearch / keyword search** over files sent — so the user can remember where a file went ("that log I sent Tuesday").

---

## Send history (Elasticsearch)

A separate Elasticsearch service keeps a record of every **filepath of files sent**. It backs `send_history_search` and gives `send_history` its recency ordering. Document shape (draft):

```json
{
  "filepath": "/path/to/sent/file.log",
  "filename": "file.log",
  "webhook_id": 1,
  "webhook_type": "discord",
  "sent_at": "2026-11-25T13:00:00Z",
  "sent_by": "agent"
}
```

---

## Deployment model

- Runs **inside the agent's Podman container**, colocated with the agent.
- Reachable by the agent via **localhost** (or container-internal network / docker gateway as needed).
- SQLite file lives on a volume inside the container environment.
- Elasticsearch runs as a separate service on the same internal network.
- No public exposure intended — the MCP endpoint is for the colocated agent only.

---

## License

MIT
