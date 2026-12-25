//! Narrow stdio adapter. The editor owns and supplies the working snapshot.
use serde_json::{json, Value};
use std::{
    io::{self, BufRead, Write},
    path::Path,
};
use toki_tools::live::{self, Query};

fn tools() -> Vec<Value> {
    [
        ("editor_selection","Read active scene, selection and working revision"),
        ("editor_inspect","Inspect an entity or rule in the unsaved scene"),
        ("editor_trace","Read up to eight recent Inspect Play ticks"),
    ].map(|(name,description)|{
        let mut properties=json!({"revision":{"type":"string"}});
        if name!="editor_selection"{properties["rule"]=json!({"type":"string"});}
        if name=="editor_inspect"{properties["entity"]=json!({"type":"integer","minimum":0});}
        json!({"name":name,"description":description,"annotations":{"readOnlyHint":true},
               "inputSchema":{"type":"object","properties":properties,"additionalProperties":false}})
    }).to_vec()
}

fn call(dir: &Path, params: &Value) -> Result<Value, i32> {
    let name = params["name"].as_str().ok_or(-32602)?;
    let tool = tools()
        .into_iter()
        .find(|t| t["name"] == name)
        .ok_or(-32602)?;
    let mut args = params.get("arguments").cloned().unwrap_or(json!({}));
    if args
        .as_object()
        .ok_or(-32602)?
        .keys()
        .any(|k| tool["inputSchema"]["properties"].get(k).is_none())
    {
        return Err(-32602);
    }
    args["tool"] = json!(name);
    let query: Query = serde_json::from_value(args).map_err(|_| -32602)?;
    if query.rule.is_some() && query.entity.is_some() {
        return Err(-32602);
    }
    let (error, text) = match live::request(dir, query) {
        Ok(data) => (false, data.to_string()),
        Err(error) => (true, error.to_string()),
    };
    Ok(json!({"isError":error,"content":[{"type":"text","text":text}]}))
}

fn dispatch(dir: &Path, request: &Value) -> Result<Value, i32> {
    if request["jsonrpc"] != "2.0" {
        return Err(-32600);
    }
    match request["method"].as_str().ok_or(-32600)? {
        "initialize" => Ok(
            json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}},
            "serverInfo":{"name":"toki","version":env!("CARGO_PKG_VERSION")}}),
        ),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools":tools()})),
        "tools/call" => call(dir, &request["params"]),
        _ => Err(-32601),
    }
}
pub fn serve(dir: &Path) -> anyhow::Result<()> {
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (id, reply) = match serde_json::from_str::<Value>(&line) {
            Ok(r) if r.get("id").is_none() && r["method"].is_string() => continue,
            Ok(r) => (r["id"].clone(), dispatch(dir, &r)),
            Err(_) => (Value::Null, Err(-32700)),
        };
        let response = match reply {
            Ok(data) => json!({"id":id,"jsonrpc":"2.0","result":data}),
            Err(code) => json!({"id":id,"jsonrpc":"2.0","error":{"code":code,"message":match code{
                -32601=>"Unknown method",-32602=>"Invalid tool or arguments",-32700=>"Parse error",_=>"Invalid request"
            }}}),
        };
        writeln!(stdout, "{response}")?;
        stdout.flush()?;
    }
    Ok(())
}
