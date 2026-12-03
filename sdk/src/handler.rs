use noctiforge_protocol::invocation::{Context, Problem};
use serde::{Serialize, de::DeserializeOwned};

pub async fn execute<F, Fut, Req, Res>(
    handler: F,
    payload: &[u8],
    context: Context,
) -> Result<Vec<u8>, Problem>
where
    F: FnOnce(Req, Context) -> Fut,
    Fut: Future<Output = Result<Res, Problem>>,
    Req: DeserializeOwned,
    Res: Serialize,
{
    let request = serde_json::from_slice(payload).map_err(|error| Problem {
        r#type: "sdk/invalid_request".into(),
        details: format!("Invalid JSON request: {error}"),
    })?;
    let response = handler(request, context).await?;
    serde_json::to_vec(&response).map_err(|error| Problem {
        r#type: "sdk/serialization_failed".into(),
        details: format!("Could not serialize handler response: {error}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> Context {
        Context {
            invocation_id: "test-invocation".into(),
            ..Context::default()
        }
    }

    #[test]
    fn forwards_context_and_serializes_response() {
        let result = futures_executor::block_on(execute(
            |request: String, context: Context| async move {
                Ok::<_, Problem>(format!("{}:{request}", context.invocation_id))
            },
            br#""hello""#,
            context(),
        ));
        assert_eq!(result.unwrap(), br#""test-invocation:hello""#);
    }

    #[test]
    fn invalid_json_becomes_problem() {
        let result = futures_executor::block_on(execute(
            |_: String, _: Context| async { Ok::<_, Problem>(()) },
            b"not json",
            context(),
        ));
        assert_eq!(result.unwrap_err().r#type, "sdk/invalid_request");
    }

    #[test]
    fn application_problem_is_preserved() {
        let result = futures_executor::block_on(execute(
            |_: String, _: Context| async {
                Err::<(), _>(Problem {
                    r#type: "app/failed".into(),
                    details: "failure".into(),
                })
            },
            br#""hello""#,
            context(),
        ));
        assert_eq!(result.unwrap_err().r#type, "app/failed");
    }
}
