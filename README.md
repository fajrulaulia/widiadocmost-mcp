# widiadocmost-mcp

MCP server (Rust) that exposes a [Docmost](https://docmost.com) wiki through MCP tools: read/write spaces, pages (Markdown), search, and comments.

## Requirements

- Rust toolchain (rustup)
- A Docmost instance (Community edition) with API access

## Configuration

Environment variables (see `.env.example`):

| Variable | Required | Description |
|---|---|---|
| `DOCMOST_URL` | yes | Instance base URL, e.g. `https://docs.example.com` |
| `DOCMOST_EMAIL` | no | Login email. Only used in stdio/local mode. NEVER set on a hosted server. |
| `DOCMOST_PASSWORD` | no | Login password. Only used in stdio/local mode. NEVER set on a hosted server. |
| `DOCMOST_HOST` | no | HTTP bind host (default `127.0.0.1`) |
| `DOCMOST_PORT` | no | HTTP bind port (default `8080`) |
| `MCP_TOKEN` | no | Optional Bearer guard for HTTP mode (empty for ChatGPT connector, which cannot send headers) |
| `CORS_ALLOWED_ORIGINS` | no | Comma-separated allowed CORS origins; empty = allow any |
| `DOCMOST_NO_SESSION_CACHE` | no | Set `1` to skip caching the JWT in `~/.cache/widiadocmost-mcp/<email>.json` |

### Per-user credentials (secure, hosted)

The HTTP server **never stores credentials**. Each client authenticates per request by
sending `X-Docmost-Email` and `X-Docmost-Password` headers. opencode config:

```json
"headers": {
  "X-Docmost-Email": "{env:DOCMOST_EMAIL}",
  "X-Docmost-Password": "{env:DOCMOST_PASSWORD}"
}
```

The Docmost JWT is cached per-email locally (0600) and reused across requests (the
login endpoint is rate-limited). It is refreshed automatically on 401.

## Build

```sh
cargo build --release
```

## Run

stdio (for opencode local / MCP Inspector, credentials read from env):

```sh
DOCMOST_URL=https://docs.example.com \
DOCMOST_EMAIL=you@example.com \
DOCMOST_PASSWORD=secret \
./target/release/widiadocmost-mcp --mode stdio
```

HTTP (Streamable HTTP on `/mcp`, SSE on `/sse` + `/messages`, health on `/health`).
No credentials on the server; clients send them per request via headers:

```sh
DOCMOST_URL=https://docs.example.com \
./target/release/widiadocmost-mcp --mode http
```

## Tools (15)

- Read: `get_current_user`, `list_spaces`, `get_space`, `list_space_pages`, `get_page` (Markdown), `search`
- Pages: `create_page` (Markdown via import), `update_page`, `delete_page`, `move_page`, `duplicate_page`, `page_history`
- Comments: `list_comments`, `create_comment`, `update_comment`

`space_id` accepts a slug or UUID everywhere (slugs are resolved automatically). `page_id` is a UUID.

## Notes

- `update_page` content replacement requires Docmost v0.71+.
- Login uses `POST /api/auth/login`; the JWT is read from the `Set-Cookie: authToken=` header (not the response body).
- The server only works against a Docmost instance reachable over HTTPS/HTTP from the server host.
