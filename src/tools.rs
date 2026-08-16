use crate::auth::Credentials;
use crate::client::Client;
use crate::services;
use rust_mcp_sdk::macros::{mcp_tool, JsonSchema};
use rust_mcp_sdk::schema::schema_utils::CallToolError;
use rust_mcp_sdk::schema::CallToolResult;
use serde::{Deserialize, Serialize};

fn to_result(res: Result<serde_json::Value, crate::error::AppError>) -> Result<CallToolResult, CallToolError> {
    match res {
        Ok(v) => Ok(CallToolResult::text_content(vec![serde_json::to_string_pretty(&v)
            .unwrap_or_else(|_| v.to_string())
            .into()])),
        Err(e) => Err(CallToolError::from_message(e.to_string())),
    }
}

// ---------- read-only ----------

#[mcp_tool(name = "get_current_user", description = "Get the current authenticated Docmost user info")]
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
pub struct GetCurrentUserTool {}

impl GetCurrentUserTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::me(c, creds).await)
    }
}

#[mcp_tool(name = "list_spaces", description = "List all spaces in the workspace")]
#[derive(Debug, Deserialize, Serialize, JsonSchema, Default)]
pub struct ListSpacesTool {}

impl ListSpacesTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::list_spaces(c, creds).await)
    }
}

#[mcp_tool(name = "get_space", description = "Get space details. space_id can be a slug or UUID.")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GetSpaceTool {
    /// Space slug or UUID
    pub space_id: String,
}

impl GetSpaceTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::space_info(c, creds, &self.space_id).await)
    }
}

#[mcp_tool(name = "list_space_pages", description = "List pages (tree) in a space. space_id can be slug or UUID.")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ListSpacePagesTool {
    /// Space slug or UUID
    pub space_id: String,
    /// Max results per request
    pub limit: Option<u32>,
    /// Pagination cursor
    pub cursor: Option<String>,
}

impl ListSpacePagesTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::list_space_pages(c, creds, &self.space_id, self.limit, self.cursor.clone()).await)
    }
}

#[mcp_tool(name = "get_page", description = "Get page metadata and content rendered as Markdown")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GetPageTool {
    /// Page UUID
    pub page_id: String,
}

impl GetPageTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        match services::page_info(c, creds, &self.page_id).await {
            Ok(page) => {
                let md = services::page_content_md(&page);
                let mut text = serde_json::to_string_pretty(&page).unwrap_or_else(|_| page.to_string());
                if !md.is_empty() {
                    text = format!("## Content\n\n{md}\n\n## Metadata\n\n```json\n{text}\n```");
                }
                Ok(CallToolResult::text_content(vec![text.into()]))
            }
            Err(e) => Err(CallToolError::from_message(e.to_string())),
        }
    }
}

#[mcp_tool(name = "search", description = "Full-text search across pages")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct SearchTool {
    /// Search query
    pub query: String,
    /// Optional space filter (slug or UUID)
    pub space_id: Option<String>,
    /// Max results
    pub limit: Option<u32>,
}

impl SearchTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::search(c, creds, &self.query, self.space_id.clone(), self.limit).await)
    }
}

// ---------- pages CRUD ----------

#[mcp_tool(name = "create_page", description = "Create a new page from Markdown content")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct CreatePageTool {
    /// Target space slug or UUID
    pub space_id: String,
    /// Page title
    pub title: String,
    /// Markdown content
    pub content: String,
    /// Optional parent page UUID
    pub parent_page_id: Option<String>,
}

impl CreatePageTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(
            services::create_page(c, creds, &self.space_id, &self.title, &self.content, self.parent_page_id.clone())
                .await,
        )
    }
}

#[mcp_tool(name = "update_page", description = "Update page title, icon and/or content (Markdown, replace)")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct UpdatePageTool {
    /// Page UUID
    pub page_id: String,
    /// New title
    pub title: Option<String>,
    /// New icon (emoji)
    pub icon: Option<String>,
    /// New Markdown content (replace). Requires Docmost v0.71+.
    pub content: Option<String>,
}

impl UpdatePageTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(
            services::update_page(c, creds, &self.page_id, self.title.clone(), self.icon.clone(), self.content.clone())
                .await,
        )
    }
}

#[mcp_tool(name = "delete_page", description = "Soft-delete a page")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct DeletePageTool {
    /// Page UUID
    pub page_id: String,
}

impl DeletePageTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::delete_page(c, creds, &self.page_id).await)
    }
}

#[mcp_tool(name = "duplicate_page", description = "Duplicate a page")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct DuplicatePageTool {
    /// Page UUID
    pub page_id: String,
}

impl DuplicatePageTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::duplicate_page(c, creds, &self.page_id).await)
    }
}

#[mcp_tool(name = "move_page", description = "Move a page to a new parent/space. position is a fractional index (5-12 chars, e.g. 'a0000').")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct MovePageTool {
    /// Page UUID
    pub page_id: String,
    /// Fractional index among siblings (5-12 characters)
    pub position: String,
    /// New parent page UUID (omit for root)
    pub parent_page_id: Option<String>,
    /// Target space UUID for cross-space moves
    pub space_id: Option<String>,
}

impl MovePageTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(
            services::move_page(c, creds, &self.page_id, self.parent_page_id.clone(), self.space_id.clone(), &self.position)
                .await,
        )
    }
}

#[mcp_tool(name = "page_history", description = "Get page version history")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct PageHistoryTool {
    /// Page UUID
    pub page_id: String,
    /// Max results
    pub limit: Option<u32>,
    /// Pagination cursor
    pub cursor: Option<String>,
}

impl PageHistoryTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::page_history(c, creds, &self.page_id, self.limit, self.cursor.clone()).await)
    }
}

// ---------- comments ----------

#[mcp_tool(name = "list_comments", description = "List comments on a page")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ListCommentsTool {
    /// Page UUID
    pub page_id: String,
    /// Max results
    pub limit: Option<u32>,
    /// Pagination cursor
    pub cursor: Option<String>,
}

impl ListCommentsTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::list_comments(c, creds, &self.page_id, self.limit, self.cursor.clone()).await)
    }
}

#[mcp_tool(name = "create_comment", description = "Add a comment to a page")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct CreateCommentTool {
    /// Page UUID
    pub page_id: String,
    /// Comment text
    pub content: String,
}

impl CreateCommentTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::create_comment(c, creds, &self.page_id, &self.content).await)
    }
}

#[mcp_tool(name = "update_comment", description = "Edit an existing comment")]
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct UpdateCommentTool {
    /// Comment UUID
    pub comment_id: String,
    /// New comment text
    pub content: String,
}

impl UpdateCommentTool {
    pub async fn call_tool(&self, c: &Client, creds: &Credentials) -> Result<CallToolResult, CallToolError> {
        to_result(services::update_comment(c, creds, &self.comment_id, &self.content).await)
    }
}
