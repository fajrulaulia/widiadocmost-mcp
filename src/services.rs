use crate::auth::Credentials;
use crate::client::Client;
use crate::error::AppError;
use serde_json::{json, Value};

fn unwrap(res: Value) -> Result<Value, AppError> {
    Ok(res.get("data").cloned().unwrap_or(res))
}

fn opt_json(v: Option<String>, key: &str, acc: &mut serde_json::Map<String, Value>) {
    if let Some(v) = v {
        acc.insert(key.to_string(), json!(v));
    }
}

// ---------- user / workspace ----------

pub async fn me(c: &Client, creds: &Credentials) -> Result<Value, AppError> {
    unwrap(c.post_json("/users/me", json!({}), creds).await?)
}

// ---------- spaces ----------

pub async fn list_spaces(c: &Client, creds: &Credentials) -> Result<Value, AppError> {
    unwrap(c.post_json("/spaces", json!({}), creds).await?)
}

pub async fn space_info(c: &Client, creds: &Credentials, space_id: &str) -> Result<Value, AppError> {
    unwrap(c.post_json("/spaces/info", json!({ "spaceId": space_id }), creds).await?)
}

pub async fn list_space_pages(
    c: &Client,
    creds: &Credentials,
    space_id: &str,
    limit: Option<u32>,
    cursor: Option<String>,
) -> Result<Value, AppError> {
    let space_id = resolve_space_id(c, creds, space_id).await?;
    let mut body = serde_json::Map::new();
    body.insert("spaceId".into(), json!(space_id));
    if let Some(l) = limit {
        body.insert("limit".into(), json!(l));
    }
    opt_json(cursor, "cursor", &mut body);
    unwrap(c.post_json("/pages/sidebar-pages", json!(body), creds).await?)
}

// ---------- pages ----------

pub async fn page_info(c: &Client, creds: &Credentials, page_id: &str) -> Result<Value, AppError> {
    unwrap(c.post_json("/pages/info", json!({ "pageId": page_id }), creds).await?)
}

fn is_uuid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 5 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_hexdigit()))
}

pub async fn resolve_space_id(
    c: &Client,
    creds: &Credentials,
    space_id: &str,
) -> Result<String, AppError> {
    if is_uuid(space_id) {
        return Ok(space_id.to_string());
    }
    space_info(c, creds, space_id)
        .await?
        .get("id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::Msg(format!("space not found: {space_id}")))
}

pub async fn create_page(
    c: &Client,
    creds: &Credentials,
    space_id: &str,
    title: &str,
    content: &str,
    parent_page_id: Option<String>,
) -> Result<Value, AppError> {
    let space_id = resolve_space_id(c, creds, space_id).await?;
    let mut md = content.to_string();
    if md.is_empty() {
        md = format!("# {title}\n");
    } else if !md.trim_start().starts_with('#') {
        md = format!("# {title}\n\n{md}");
    }
    let mut fields = vec![("spaceId".to_string(), space_id.to_string())];
    if let Some(p) = parent_page_id {
        fields.push(("parentPageId".to_string(), p));
    }
    let file = (
        "file".to_string(),
        format!("{title}.md"),
        md.into_bytes(),
        "text/markdown".to_string(),
    );
    unwrap(c.post_multipart("/pages/import", fields, Some(file), creds).await?)
}

pub async fn update_page(
    c: &Client,
    creds: &Credentials,
    page_id: &str,
    title: Option<String>,
    icon: Option<String>,
    content: Option<String>,
) -> Result<Value, AppError> {
    let mut body = serde_json::Map::new();
    body.insert("pageId".into(), json!(page_id));
    opt_json(title, "title", &mut body);
    opt_json(icon, "icon", &mut body);
    if let Some(content) = content {
        body.insert("content".into(), json!(content));
        body.insert("format".into(), json!("markdown"));
        body.insert("operation".into(), json!("replace"));
    }
    unwrap(c.post_json("/pages/update", json!(body), creds).await?)
}

pub async fn delete_page(c: &Client, creds: &Credentials, page_id: &str) -> Result<Value, AppError> {
    unwrap(c.post_json("/pages/delete", json!({ "pageId": page_id }), creds).await?)
}

pub async fn duplicate_page(c: &Client, creds: &Credentials, page_id: &str) -> Result<Value, AppError> {
    unwrap(c.post_json("/pages/duplicate", json!({ "pageId": page_id }), creds).await?)
}

pub async fn move_page(
    c: &Client,
    creds: &Credentials,
    page_id: &str,
    parent_page_id: Option<String>,
    space_id: Option<String>,
    position: &str,
) -> Result<Value, AppError> {
    let mut body = serde_json::Map::new();
    body.insert("pageId".into(), json!(page_id));
    body.insert("position".into(), json!(position));
    opt_json(parent_page_id, "parentPageId", &mut body);
    opt_json(space_id, "spaceId", &mut body);
    unwrap(c.post_json("/pages/move", json!(body), creds).await?)
}

pub async fn page_history(
    c: &Client,
    creds: &Credentials,
    page_id: &str,
    limit: Option<u32>,
    cursor: Option<String>,
) -> Result<Value, AppError> {
    let mut body = serde_json::Map::new();
    body.insert("pageId".into(), json!(page_id));
    if let Some(l) = limit {
        body.insert("limit".into(), json!(l));
    }
    opt_json(cursor, "cursor", &mut body);
    unwrap(c.post_json("/pages/history", json!(body), creds).await?)
}

// ---------- search ----------

pub async fn search(
    c: &Client,
    creds: &Credentials,
    query: &str,
    space_id: Option<String>,
    limit: Option<u32>,
) -> Result<Value, AppError> {
    let space_id = match space_id {
        Some(s) => Some(resolve_space_id(c, creds, &s).await?),
        None => None,
    };
    let mut body = serde_json::Map::new();
    body.insert("query".into(), json!(query));
    opt_json(space_id, "spaceId", &mut body);
    if let Some(l) = limit {
        body.insert("limit".into(), json!(l));
    }
    unwrap(c.post_json("/search", json!(body), creds).await?)
}

// ---------- comments ----------

pub fn wrap_text_as_prosemirror(text: &str) -> String {
    let mut paragraphs: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.trim().is_empty() {
            paragraphs.push(json!({ "type": "paragraph" }));
        } else {
            paragraphs.push(json!({
                "type": "paragraph",
                "content": [{ "type": "text", "text": line }]
            }));
        }
    }
    if paragraphs.is_empty() {
        paragraphs.push(json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] }));
    }
    serde_json::to_string(&json!({ "type": "doc", "content": paragraphs })).unwrap_or_default()
}

pub async fn list_comments(
    c: &Client,
    creds: &Credentials,
    page_id: &str,
    limit: Option<u32>,
    cursor: Option<String>,
) -> Result<Value, AppError> {
    let mut body = serde_json::Map::new();
    body.insert("pageId".into(), json!(page_id));
    if let Some(l) = limit {
        body.insert("limit".into(), json!(l));
    }
    opt_json(cursor, "cursor", &mut body);
    unwrap(c.post_json("/comments", json!(body), creds).await?)
}

pub async fn create_comment(
    c: &Client,
    creds: &Credentials,
    page_id: &str,
    content: &str,
) -> Result<Value, AppError> {
    let pm = wrap_text_as_prosemirror(content);
    unwrap(
        c.post_json("/comments/create", json!({ "pageId": page_id, "content": pm }), creds)
            .await?,
    )
}

pub async fn update_comment(
    c: &Client,
    creds: &Credentials,
    comment_id: &str,
    content: &str,
) -> Result<Value, AppError> {
    let pm = wrap_text_as_prosemirror(content);
    unwrap(
        c.post_json(
            "/comments/update",
            json!({ "commentId": comment_id, "content": pm }),
            creds,
        )
        .await?,
    )
}

// ---------- ProseMirror JSON -> Markdown ----------

fn marks_str(node: &Value) -> String {
    let mut out = String::new();
    if let Some(marks) = node.get("marks").and_then(|m| m.as_array()) {
        for m in marks {
            match m["type"].as_str() {
                Some("bold") => out.push_str("**"),
                Some("italic") => out.push('*'),
                Some("code") => out.push('`'),
                Some("strike") => out.push_str("~~"),
                _ => {}
            }
        }
    }
    out
}

fn text_marks(node: &Value) -> String {
    let text = node.get("text").and_then(|t| t.as_str()).unwrap_or_default();
    let mut out = String::new();
    if let Some(link) = node.get("marks").and_then(|m| m.as_array()).and_then(|a| {
        a.iter().find(|m| m["type"] == "link")
    })
        && let Some(href) = link["attrs"]["href"].as_str() {
            out.push_str(&format!("[{text}]({href})"));
            return out;
        }
    let pre = marks_str(node);
    let post = pre.clone();
    if pre.is_empty() {
        out.push_str(text);
    } else {
        out.push_str(&format!("{pre}{text}{post}"));
    }
    out
}

fn node_to_md(node: &Value, depth: usize) -> String {
    let t = node.get("type").and_then(|t| t.as_str()).unwrap_or("paragraph");
    let content = node.get("content").and_then(|c| c.as_array()).cloned();
    let indent = "\t".repeat(depth);
    match t {
        "doc" => content
            .map(|c| c.iter().map(|n| node_to_md(n, depth)).collect::<Vec<_>>().join("\n"))
            .unwrap_or_default(),
        "paragraph" => {
            let text = content
                .map(|c| {
                    c.iter()
                        .map(|n| node_to_md(n, depth + 1))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            if text.trim().is_empty() {
                String::new()
            } else {
                format!("{text}\n")
            }
        }
        "heading" => {
            let level = node.get("attrs").and_then(|a| a.get("level")).and_then(|l| l.as_u64()).unwrap_or(1);
            let text = content
                .map(|c| c.iter().map(|n| node_to_md(n, depth + 1)).collect::<String>())
                .unwrap_or_default();
            format!("{} {}\n", "#".repeat(level as usize), text.trim_end())
        }
        "text" => text_marks(node),
        "hardBreak" => "\n".to_string(),
        "horizontalRule" => "\n---\n".to_string(),
        "blockquote" => content
            .map(|c| {
                c.iter()
                    .map(|n| {
                        node_to_md(n, depth)
                            .lines()
                            .map(|l| format!("> {l}"))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default(),
        "codeBlock" => {
            let text = content
                .map(|c| {
                    c.iter()
                        .filter_map(|n| n.get("text").and_then(|t| t.as_str()))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            format!("```\n{text}\n```\n")
        }
        "bulletList" => content
            .map(|c| {
                c.iter()
                    .map(|n| {
                        let inner = node_to_md(n, depth + 1);
                        inner
                            .lines()
                            .map(|l| format!("{indent}- {l}"))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default(),
        "orderedList" => content
            .map(|c| {
                c.iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let inner = node_to_md(n, depth + 1);
                        inner
                            .lines()
                            .map(|l| format!("{indent}{}. {l}", i + 1))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default(),
        "listItem" => content
            .map(|c| c.iter().map(|n| node_to_md(n, depth + 1)).collect::<Vec<_>>().join(""))
            .unwrap_or_default(),
        "table" => content
            .map(|c| {
                let rows: Vec<String> = c
                    .iter()
                    .filter_map(|r| r.get("type").and_then(|t| t.as_str()))
                    .filter(|t| *t == "tableRow")
                    .map(|_| {
                        // simplified: render row cells joined by |
                        let cells: Vec<String> = c
                            .iter()
                            .filter(|r| r["type"] == "tableRow")
                            .flat_map(|r| {
                                r["content"]
                                    .as_array()
                                    .map(|cells| {
                                        cells
                                            .iter()
                                            .map(|cell| {
                                                cell["content"]
                                                    .as_array()
                                                    .map(|ps| {
                                                        ps.iter()
                                                            .map(|p| node_to_md(p, 0).trim().to_string())
                                                            .collect::<Vec<_>>()
                                                            .join(" ")
                                                    })
                                                    .unwrap_or_default()
                                            })
                                            .collect::<Vec<_>>()
                                    })
                                    .unwrap_or_default()
                            })
                            .collect();
                        format!("| {} |", cells.join(" | "))
                    })
                    .collect();
                rows.join("\n")
            })
            .unwrap_or_default(),
        _ => content
            .map(|c| c.iter().map(|n| node_to_md(n, depth)).collect::<Vec<_>>().join(""))
            .unwrap_or_default(),
    }
}

pub fn prosemirror_to_markdown(content: &Value) -> String {
    node_to_md(content, 0).trim().to_string()
}

/// Pretty-render a page's content field: markdown when possible, else JSON.
pub fn page_content_md(page: &Value) -> String {
    if let Some(md) = page.get("content").and_then(|c| c.as_str()) {
        return md.to_string();
    }
    if let Some(obj) = page.get("content").and_then(|c| c.as_object()) {
        return prosemirror_to_markdown(&serde_json::Value::Object(obj.clone()));
    }
    page.get("content")
        .map(|c| serde_json::to_string_pretty(c).unwrap_or_else(|_| c.to_string()))
        .unwrap_or_default()
}
