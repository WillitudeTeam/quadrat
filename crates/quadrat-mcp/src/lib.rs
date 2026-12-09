//! Domain-agnostic MCP Apps (`io.modelcontextprotocol/ui`, `text/html;profile=mcp-app`)
//! JSON-RPC 2.0 protocol helpers, composable view CSS/JS building blocks, and HTML view shell.
//!
//! ## Public Surface
//!
//! - **Protocol & Capability Constants**: [`VIEW_MIME`], [`VIEWS_EXTENSION`],
//!   [`PROTOCOL_VERSIONS`], [`APP_PROTOCOL_VERSION`], [`APP_PROTOCOL_VERSIONS`],
//!   [`INVALID_PARAMS`], [`METHOD_NOT_FOUND`], [`NO_VIEW`], and [`Refusal`].
//! - **JSON-RPC & MCP Tool/Resource Helpers**: [`supports_view_protocol`], [`draws_views`],
//!   [`negotiate_protocol_version`], [`initialized_result`], [`ok_response`], [`error_response`],
//!   [`tool_result`], [`view_resource`], [`view_read_result`], [`asked_for`], [`opt_str`],
//!   [`opt_bool`], and [`string_list`].
//! - **Composable View Shell ([`view`])**: [`VIEW_BASE_CSS`], [`FALLBACK_CSS`], [`POPOVER_CSS`],
//!   [`POPOVER_JS`], [`MCP_BRIDGE_JS`], [`VIEW_SHELL_JS`], [`view_styles_css`],
//!   [`ViewShellConfig`], [`render_view_page`], [`escape_html`], [`escape_inline_json`], and
//!   [`escape_style_content`].

pub mod view;

use serde_json::{Value, json};

pub use view::{
    FALLBACK_CSS, MCP_BRIDGE_JS, POPOVER_CSS, POPOVER_JS, VIEW_BASE_CSS, VIEW_SHELL_JS,
    ViewShellConfig, escape_html, escape_inline_json, escape_style_content, render_view_page,
    view_styles_css,
};

/// MIME type for an MCP App HTML view resource.
pub const VIEW_MIME: &str = "text/html;profile=mcp-app";

/// Capability extension key declared by hosts that render MCP App views.
pub const VIEWS_EXTENSION: &str = "io.modelcontextprotocol/ui";

/// MCP protocol versions supported, newest first.
pub const PROTOCOL_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];

/// MCP Apps UI bridge protocol version used by view iframes in `ui/initialize`.
pub const APP_PROTOCOL_VERSION: &str = "2026-01-26";

/// MCP Apps view protocol versions supported by embedded iframes, newest first.
pub const APP_PROTOCOL_VERSIONS: [&str; 1] = [APP_PROTOCOL_VERSION];

/// Standard JSON-RPC 2.0 error codes used by MCP servers.
pub const INVALID_PARAMS: i64 = -32602;
pub const METHOD_NOT_FOUND: i64 = -32601;

/// Default prefix prepended to tool text when the host did not advertise MCP Apps view support.
pub const NO_VIEW: &str = "This host did not say it draws views, so the person may see none.";

/// JSON-RPC error code and message pair.
pub type Refusal = (i64, String);

/// Returns whether the host's `io.modelcontextprotocol/ui` extension advertises a compatible
/// MCP Apps UI bridge protocol revision (or omits explicit revision pinning).
#[must_use]
pub fn supports_view_protocol(ui_ext: &Value) -> bool {
    if let Some(version) = ui_ext.get("protocolVersion") {
        return version
            .as_str()
            .is_some_and(|v| APP_PROTOCOL_VERSIONS.contains(&v));
    }
    if let Some(versions) = ui_ext.get("protocolVersions") {
        return versions.as_array().is_some_and(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .any(|v| APP_PROTOCOL_VERSIONS.contains(&v))
        });
    }
    true
}

/// Returns whether the host's `initialize` params advertise support for [`VIEW_MIME`]
/// and a compatible MCP Apps UI protocol revision when one is declared.
#[must_use]
pub fn draws_views(params: &Value) -> bool {
    let ui_ext = &params["capabilities"]["extensions"][VIEWS_EXTENSION];
    let has_mime = ui_ext["mimeTypes"]
        .as_array()
        .is_some_and(|kinds| kinds.iter().any(|kind| kind == VIEW_MIME));
    has_mime && supports_view_protocol(ui_ext)
}

/// Negotiates the MCP protocol version from `initialize` params, defaulting to the newest
/// supported version when absent or unknown.
#[must_use]
pub fn negotiate_protocol_version(params: &Value) -> &'static str {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    asked
        .and_then(|asked| {
            PROTOCOL_VERSIONS
                .iter()
                .copied()
                .find(|version| *version == asked)
        })
        .unwrap_or(PROTOCOL_VERSIONS[0])
}

/// Builds a standard `initialize` result payload.
#[must_use]
pub fn initialized_result(
    params: &Value,
    server_name: &str,
    server_version: &str,
    instructions: &str,
) -> Value {
    json!({
        "protocolVersion": negotiate_protocol_version(params),
        "capabilities": { "tools": {}, "resources": {} },
        "serverInfo": { "name": server_name, "version": server_version },
        "instructions": instructions,
    })
}

/// Wraps a JSON-RPC 2.0 success response.
#[must_use]
pub fn ok_response(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// Wraps a JSON-RPC 2.0 error response.
#[must_use]
pub fn error_response(id: Value, code: i64, message: String) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message },
    })
}

/// Builds a standard MCP `tools/call` result with text content and optional structured content.
#[must_use]
pub fn tool_result(text: String, structured_content: Option<Value>, is_error: bool) -> Value {
    let mut result = json!({ "content": [{ "type": "text", "text": text }] });
    if let Some(structured) = structured_content {
        result["structuredContent"] = structured;
    }
    if is_error {
        result["isError"] = json!(true);
    }
    result
}

/// Builds one `resources/list` entry for an MCP App view.
#[must_use]
pub fn view_resource(uri: &str, name: &str, title: &str, description: &str) -> Value {
    json!({
        "uri": uri,
        "name": name,
        "title": title,
        "description": description,
        "mimeType": VIEW_MIME,
    })
}

/// Handles `resources/read` for a single MCP App view URI.
pub fn view_read_result(
    params: &Value,
    expected_uri: &str,
    html: impl FnOnce() -> String,
) -> Result<Value, Refusal> {
    let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
    if uri != expected_uri {
        return Err((INVALID_PARAMS, format!("{uri}: no such resource")));
    }
    Ok(json!({
        "contents": [{
            "uri": expected_uri,
            "mimeType": VIEW_MIME,
            "text": html(),
            "_meta": { "ui": { "prefersBorder": false } },
        }],
    }))
}

/// Summarizes an incoming JSON-RPC request for stderr logging; returns `None` for notifications
/// or responses.
#[must_use]
pub fn asked_for(message: &Value) -> Option<String> {
    let method = message.get("method")?.as_str()?;
    message.get("id")?;
    let params = &message["params"];
    let of = match method {
        "initialize" if draws_views(params) => "the host says it draws views".to_owned(),
        "initialize" => "the host does not say it draws views".to_owned(),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            match &params["arguments"] {
                Value::Null => name.to_owned(),
                arguments => format!("{name} {arguments}"),
            }
        }
        "resources/read" => params["uri"].as_str().unwrap_or_default().to_owned(),
        _ => String::new(),
    };
    Some(format!("{method} {of}").trim_end().to_owned())
}

/// Reads an optional non-empty trimmed string argument from tool arguments.
pub fn opt_str(arguments: &Value, named: &str) -> Result<Option<String>, Refusal> {
    match arguments.get(named) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
        }
        Some(_) => Err((INVALID_PARAMS, format!("`{named}` must be a string"))),
    }
}

/// Reads an optional boolean argument from tool arguments.
pub fn opt_bool(arguments: &Value, named: &str) -> Result<Option<bool>, Refusal> {
    match arguments.get(named) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err((INVALID_PARAMS, format!("`{named}` must be a boolean"))),
    }
}

/// Reads an optional list of string ids from tool arguments.
pub fn string_list(arguments: &Value, named: &str) -> Result<Vec<String>, Refusal> {
    let wrong = || {
        (
            INVALID_PARAMS,
            format!("`{named}` is a list of ids, each a string"),
        )
    };
    match arguments.get(named) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(listed)) => listed
            .iter()
            .map(|id| id.as_str().map(str::to_owned).ok_or_else(wrong))
            .collect(),
        Some(_) => Err(wrong()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_views_checks_mcp_app_mime_type() {
        let supported = json!({
            "capabilities": {
                "extensions": {
                    VIEWS_EXTENSION: { "mimeTypes": [VIEW_MIME] }
                }
            }
        });
        assert!(draws_views(&supported));
        assert!(!draws_views(&json!({})));
        assert!(!draws_views(&json!({
            "capabilities": { "extensions": { VIEWS_EXTENSION: { "mimeTypes": ["text/plain"] } } }
        })));
    }

    #[test]
    fn draws_views_validates_declared_ui_protocol_version() {
        assert!(!draws_views(&json!({
            "capabilities": {
                "extensions": {
                    VIEWS_EXTENSION: {
                        "mimeTypes": [VIEW_MIME],
                        "protocolVersion": "2025-01-01"
                    }
                }
            }
        })));
        assert!(!draws_views(&json!({
            "capabilities": {
                "extensions": {
                    VIEWS_EXTENSION: {
                        "mimeTypes": [VIEW_MIME],
                        "protocolVersions": ["2025-01-01", "2025-11-25"]
                    }
                }
            }
        })));
        assert!(draws_views(&json!({
            "capabilities": {
                "extensions": {
                    VIEWS_EXTENSION: {
                        "mimeTypes": [VIEW_MIME],
                        "protocolVersion": APP_PROTOCOL_VERSIONS[0]
                    }
                }
            }
        })));
        assert!(draws_views(&json!({
            "capabilities": {
                "extensions": {
                    VIEWS_EXTENSION: {
                        "mimeTypes": [VIEW_MIME],
                        "protocolVersions": ["2025-11-25", APP_PROTOCOL_VERSIONS[0]]
                    }
                }
            }
        })));
    }

    #[test]
    fn negotiates_known_versions_and_falls_back_to_newest() {
        assert_eq!(
            negotiate_protocol_version(&json!({ "protocolVersion": "2025-06-18" })),
            "2025-06-18"
        );
        assert_eq!(
            negotiate_protocol_version(&json!({ "protocolVersion": "1999-01-01" })),
            PROTOCOL_VERSIONS[0]
        );
        assert_eq!(negotiate_protocol_version(&json!({})), PROTOCOL_VERSIONS[0]);
    }

    #[test]
    fn view_read_result_validates_uri_and_sets_border_hint() {
        let Ok(ok) = view_read_result(
            &json!({ "uri": "ui://example/view" }),
            "ui://example/view",
            || "<html></html>".to_owned(),
        ) else {
            panic!("matching uri should succeed");
        };
        assert_eq!(ok["contents"][0]["mimeType"], VIEW_MIME);
        assert_eq!(ok["contents"][0]["_meta"]["ui"]["prefersBorder"], false);

        let err = view_read_result(
            &json!({ "uri": "ui://example/other" }),
            "ui://example/view",
            String::new,
        );
        assert!(matches!(err, Err((INVALID_PARAMS, _))));
    }

    #[test]
    fn argument_extractors_validate_types() {
        assert_eq!(
            opt_str(&json!({ "k": "  abc " }), "k"),
            Ok(Some("abc".to_owned()))
        );
        assert_eq!(opt_str(&json!({ "k": "   " }), "k"), Ok(None));
        assert!(opt_str(&json!({ "k": 1 }), "k").is_err());

        assert_eq!(opt_bool(&json!({ "b": true }), "b"), Ok(Some(true)));
        assert!(opt_bool(&json!({ "b": "yes" }), "b").is_err());

        assert_eq!(
            string_list(&json!({ "ids": ["a", "b"] }), "ids"),
            Ok(vec!["a".to_owned(), "b".to_owned()])
        );
        assert!(string_list(&json!({ "ids": [1] }), "ids").is_err());
    }

    #[test]
    fn asked_for_formats_requests_and_ignores_notifications() {
        assert_eq!(
            asked_for(&json!({ "method": "notifications/initialized" })),
            None
        );
        assert_eq!(
            asked_for(&json!({
                "id": 1,
                "method": "initialize",
                "params": {
                    "capabilities": { "extensions": { VIEWS_EXTENSION: { "mimeTypes": [VIEW_MIME] } } }
                }
            })),
            Some("initialize the host says it draws views".to_owned())
        );
        assert_eq!(
            asked_for(&json!({
                "id": 2,
                "method": "resources/read",
                "params": { "uri": "ui://example/view" }
            })),
            Some("resources/read ui://example/view".to_owned())
        );
    }
}
