use serde::{Deserialize, Serialize, de::DeserializeOwned};
use ts_rs::TS;

/// 통신 번호. 동사나 필드를 더할 때는 그대로 두고, 없애거나 뜻을 바꿀 때만 올린다.
pub const PROTOCOL: u32 = 1;

/// 데몬에 부탁할 수 있는 일 하나.
pub trait Verb {
    const NAME: &'static str;
    type Params: Serialize + DeserializeOwned;
    type Result: Serialize + DeserializeOwned;
}

/// 연결한 뒤 처음 나누는 인사. 통신 번호가 달라도 늘 통해야 한다.
pub struct Hello;

impl Verb for Hello {
    const NAME: &'static str = "hello";
    type Params = HelloParams;
    type Result = HelloResult;
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct HelloParams {
    /// 부른 쪽의 통신 번호.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub protocol: Option<u32>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct HelloResult {
    /// 데몬의 통신 번호.
    pub protocol: u32,
    /// 데몬의 버전.
    pub version: String,
}
