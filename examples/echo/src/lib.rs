// This example is a WASM guest; its entry points are generated only on WASM.
#![cfg(target_arch = "wasm32")]

use noctiforge_sdk::{Context, Problem, handler};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Request {
    name: String,
}

#[derive(Serialize)]
struct Response {
    msg: String,
}

#[handler]
async fn echo(req: Request, _ctx: Context) -> Result<Response, Problem> {
    if req.name.is_empty() {
        return Err(Problem {
            r#type: "echo/empty_message".into(),
            details: "Name cannot be empty".into(),
        });
    }

    Ok(Response {
        msg: format!("Hello {}", req.name),
    })
}
