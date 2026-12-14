use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
fn dispatch(req: &Value) -> Option<Value> {
    let id = req.get("id")?;
    let fail = |code: i32, msg: &str| {
        Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":msg}}))
    };
    let result = match req["method"].as_str()? {
        "initialize" => {
            json!({"protocolVersion":"2025-06-18","serverInfo":{"name":"contextzero","version":env!("CARGO_PKG_VERSION")},"capabilities":{"tools":{}}})
        }
        "ping" => json!({}),
        "tools/list" => {
            json!({"tools":[{"name":"reduce_log","description":"Fold repeated text and retain important errors in a supplied log. No command execution.","inputSchema":{"type":"object","properties":{"text":{"type":"string"},"lines":{"type":"integer","minimum":1,"maximum":500}},"required":["text"]}}]})
        }
        "tools/call" if req["params"]["name"] == "reduce_log" => {
            let args = &req["params"]["arguments"];
            let Some(text) = args["text"].as_str() else {
                return fail(-32602, "text required");
            };
            let n = args.get("lines").map_or(80, |v| v.as_u64().unwrap_or(0));
            if !(1..=500).contains(&n) || text.len() > 8 * 1024 * 1024 {
                return fail(-32602, "use 1-500 lines and up to 8 MiB");
            }
            json!({"content":[{"type":"text","text":super::reduce(text,n as usize)}],"isError":false})
        }
        "tools/call" => return fail(-32602, "unknown tool"),
        _ => return fail(-32601, "unknown method"),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn serve() -> anyhow::Result<()> {
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let reply = match serde_json::from_str(&line?) {
            Ok(v) => dispatch(&v),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"parse error"}}),
            ),
        };
        if let Some(r) = reply {
            writeln!(stdout, "{r}")?;
            stdout.flush()?
        }
    }
    Ok(())
}
#[test]
fn protocol() {
    assert!(dispatch(&json!({"method":"notifications/initialized"})).is_none());
    let reply=dispatch(&json!({"id":1,"method":"tools/call","params":{"name":"reduce_log","arguments":{"text":"a\na"}}})).unwrap();
    assert_eq!(reply["result"]["content"][0]["text"], "[x2] a")
}
