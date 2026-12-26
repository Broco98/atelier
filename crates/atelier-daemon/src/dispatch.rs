use atelier_protocol::{
    ErrorCode, Hello, HelloParams, HelloResult, PROTOCOL, Request, Response, RpcError, Verb,
};
use serde_json::Value;

/// 한 줄을 받아 답 하나를 만든다. 잘못된 줄에도 답하고 연결은 유지한다.
pub fn answer(line: &str) -> Response {
    let message: Value = match serde_json::from_str(line) {
        Ok(message) => message,
        Err(error) => {
            let refusal = RpcError::new(ErrorCode::Parse, format!("JSON이 아닙니다: {error}"));
            return Response::new(Value::Null, Err(refusal));
        }
    };
    let id = message.get("id").cloned().unwrap_or_default();
    match serde_json::from_value::<Request>(message) {
        Ok(request) => Response::new(id, run(&request.method, request.params)),
        Err(error) => {
            let refusal = RpcError::new(
                ErrorCode::InvalidRequest,
                format!("요청의 모양이 다릅니다: {error}"),
            );
            Response::new(id, Err(refusal))
        }
    }
}

fn run(verb: &str, params: Value) -> Result<Value, RpcError> {
    match verb {
        Hello::NAME => handle::<Hello>(params, hello),
        _ => Err(RpcError::new(
            ErrorCode::UnknownVerb,
            format!("지원하지 않는 동사입니다: {verb}"),
        )),
    }
}

fn handle<V: Verb>(params: Value, act: fn(V::Params) -> V::Result) -> Result<Value, RpcError> {
    let params = if params.is_null() {
        Value::Object(Default::default())
    } else {
        params
    };
    let invalid = |error| RpcError::new(ErrorCode::InvalidParams, format!("{}: {error}", V::NAME));
    let params = serde_json::from_value(params).map_err(invalid)?;
    serde_json::to_value(act(params)).map_err(invalid)
}

fn hello(_: HelloParams) -> HelloResult {
    HelloResult {
        protocol: PROTOCOL,
        version: env!("CARGO_PKG_VERSION").into(),
    }
}
