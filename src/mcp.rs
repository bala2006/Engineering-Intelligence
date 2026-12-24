//! Read-only stdio facade. The registry owns all selection-independent behavior.
use crate::{
    args::Failure,
    catalog,
    json::{self, Value, object},
    registry,
};
use std::{
    io::{self, BufRead, Write},
    path::Path,
};

const OPS: [(&str, &str, &str); 10] = [
    (
        "shortlist",
        "Rank brief cross-domain candidates by search terms. Use next as start.",
        "query active start limit budget",
    ),
    (
        "master",
        "Read the Engineering Intelligence policy and master instructions",
        "",
    ),
    ("stats", "Count skills by domain", "budget"),
    (
        "discover",
        "Get candidate descriptions in a chosen domain",
        "domain query tag page limit budget",
    ),
    (
        "search",
        "Filter descriptions by query or exact trigger tag",
        "domain query tag page limit budget",
    ),
    (
        "metadata",
        "Inspect skill triggers, size and dependencies",
        "ids budget",
    ),
    ("resolve", "Preview dependency-first order", "ids budget"),
    (
        "get",
        "Read selected skills with dependencies",
        "ids active budget",
    ),
    (
        "references",
        "Read selected worked guides",
        "ids active budget",
    ),
    (
        "validate",
        "Check integrity and optionally an exact version",
        "ids version budget",
    ),
];

fn schema((op, desc, fields): &(&str, &str, &str)) -> Value {
    let props = fields
        .split_whitespace()
        .map(|k| {
            let ty = match k {
                "ids" | "active" => object([
                    ("type", "array".into()),
                    ("items", object([("type", "string".into())])),
                    ("minItems", 1usize.into()),
                ]),
                "page" | "limit" | "budget" | "start" => {
                    object([("type", "integer".into()), ("minimum", 1usize.into())])
                }
                _ => object([("type", "string".into())]),
            };
            (k.to_string(), ty)
        })
        .collect();
    object([
        ("name", Value::String(format!("ei_{op}"))),
        ("description", (*desc).into()),
        (
            "annotations",
            object([
                ("readOnlyHint", true.into()),
                ("openWorldHint", false.into()),
            ]),
        ),
        (
            "inputSchema",
            object([
                ("type", "object".into()),
                ("properties", Value::Object(props)),
                ("additionalProperties", false.into()),
                (
                    "required",
                    fields
                        .split_whitespace()
                        .filter(|&s| s == "ids" || (*op == "shortlist" && s == "query"))
                        .collect(),
                ),
            ]),
        ),
    ])
}

fn call(root: &Path, params: &Value) -> Result<Value, &'static str> {
    let op = params
        .get("name")
        .and_then(Value::as_str)
        .and_then(|n| n.strip_prefix("ei_"))
        .ok_or("expected ei_ tool")?;
    let (_, _, fields) = OPS
        .iter()
        .find(|(name, _, _)| *name == op)
        .ok_or("unknown tool")?;
    let mut args = vec![op.to_owned()];
    if let Some(input) = params.get("arguments") {
        for (key, item) in input.as_object().ok_or("expected object")? {
            if !fields.split_whitespace().any(|f| f == key) {
                return Err("unknown option");
            }
            match key.as_str() {
                "ids" | "active" => {
                    let list = item
                        .as_array()
                        .filter(|v| !v.is_empty())
                        .ok_or("expected ID list")?;
                    for id in list {
                        let id = id
                            .as_str()
                            .filter(|s| catalog::valid_id(s))
                            .ok_or("invalid ID")?;
                        args.push(if key == "ids" {
                            id.to_string()
                        } else {
                            format!("--active={id}")
                        });
                    }
                }
                "budget" | "limit" | "page" | "start" => args.push(format!(
                    "--{key}={}",
                    item.as_i64()
                        .filter(|n| *n > 0)
                        .ok_or("expected positive integer")?
                )),
                _ => args.push(format!("--{key}={}", item.as_str().ok_or("expected text")?)),
            }
        }
    }
    let out = if op == "master" {
        catalog::load(root).and_then(|data| catalog::master(root, &data))
    } else {
        registry::run(root, &args).map_err(|e| match e {
            Failure::Usage(s) | Failure::Runtime(s) => s,
        })
    };
    let failed = out.is_err();
    Ok(object([
        ("isError", failed.into()),
        (
            "content",
            Value::Array(vec![object([
                ("type", "text".into()),
                ("text", Value::String(out.unwrap_or_else(|s| s))),
            ])]),
        ),
    ]))
}

#[derive(Default)]
enum State {
    #[default]
    New,
    Waiting,
    Ready,
}

fn reply(root: &Path, line: &str, state: &mut State) -> Option<Value> {
    let req = json::parse(line);
    let id = req
        .as_ref()
        .ok()
        .and_then(|r| r.get("id"))
        .cloned()
        .unwrap_or(Value::Null);
    let envelope =
        |key, value| object([("jsonrpc", "2.0".into()), ("id", id.clone()), (key, value)]);
    let error = |code: i64, msg: &str| {
        Some(envelope(
            "error",
            object([("code", code.into()), ("message", msg.into())]),
        ))
    };
    let Ok(req) = req else {
        return error(-32700, "parse error");
    };
    let Some(method) = req.get("method").and_then(Value::as_str) else {
        return error(-32600, "invalid request");
    };
    if req.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return error(-32600, "invalid request");
    }
    if req.get("id").is_none() {
        if method == "notifications/initialized" && matches!(state, State::Waiting) {
            *state = State::Ready
        }
        return None;
    }
    if id.as_i64().is_none() && id.as_str().is_none() {
        return error(-32600, "invalid id");
    }
    let result = match method {
        "initialize" if matches!(state, State::New) => {
            *state = State::Waiting;
            object([
                ("protocolVersion", "2025-06-18".into()),
                ("capabilities", object([("tools", object([]))])),
                (
                    "serverInfo",
                    object([
                        ("name", "engineering-intelligence".into()),
                        ("version", env!("CARGO_PKG_VERSION").into()),
                    ]),
                ),
            ])
        }
        "ping" => object([]),
        _ if !matches!(state, State::Ready) => return error(-32002, "initialize first"),
        "tools/list" => object([("tools", OPS.iter().map(schema).collect())]),
        "tools/call" => match call(root, req.get("params").unwrap_or(&Value::Null)) {
            Ok(result) => result,
            Err(msg) => return error(-32602, msg),
        },
        _ => return error(-32601, "unknown method"),
    };
    Some(envelope("result", result))
}

pub fn serve(root: &Path) -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut state = State::default();
    for line in io::stdin().lock().lines() {
        if let Some(value) = reply(root, &line?, &mut state) {
            writeln!(out, "{}", json::stringify(&value))?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortlist_accepts_numeric_cursor_and_skips_retained_ids() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let params=json::parse(r#"{"name":"ei_shortlist","arguments":{"query":"graph Rust traversal","start":2,"limit":1,"active":["software-rust"]}}"#).unwrap();
        let result = call(root, &params).unwrap();
        let text = result.get("content").unwrap().as_array().unwrap()[0]
            .get("text")
            .unwrap()
            .as_str()
            .unwrap();
        let parsed = json::parse(text).unwrap();
        let items = parsed
            .get("data")
            .unwrap()
            .get("candidates")
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(items.len(), 1);
        assert_ne!(items[0].0, "software-rust");
        assert_ne!(items[0].0, "software-graphs");
    }

    #[test]
    fn handshake_and_read_only_tools() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut state = State::default();
        let mut send = |method: &str, params: &str| {
            reply(
                root,
                &format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":{params}}}"#),
                &mut state,
            )
            .unwrap()
        };
        assert!(send("tools/list", "{}").get("error").is_some());
        assert!(send("initialize", "{}").get("result").is_some());
        assert!(
            reply(
                root,
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
                &mut state
            )
            .is_none()
        );
        let list = reply(
            root,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            &mut state,
        )
        .unwrap();
        assert_eq!(
            list.get("result")
                .unwrap()
                .get("tools")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            10
        );
        for name in [
            "master",
            "stats",
            "shortlist",
            "search",
            "discover",
            "metadata",
            "get",
            "resolve",
            "references",
            "validate",
            "uninstall",
        ] {
            let args = if name == "shortlist" {
                r#"{"query":"retries outbox"}"#
            } else if ["master", "stats", "search", "discover"].contains(&name) {
                "{}"
            } else {
                r#"{"ids":["software-rust"]}"#
            };
            let params =
                json::parse(&format!(r#"{{"name":"ei_{name}","arguments":{args}}}"#)).unwrap();
            let response = call(root, &params);
            if name == "uninstall" {
                assert!(response.is_err())
            } else {
                assert_eq!(response.unwrap().get("isError"), Some(&Value::Bool(false)))
            }
        }
    }
}
