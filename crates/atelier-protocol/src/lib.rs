//! 데몬과 주고받는 말. 데몬, cli, desktop이 함께 쓴다.

mod client;
mod data_dir;
mod message;
mod verbs;

pub use client::{CallError, Client};
pub use data_dir::DataDir;
pub use message::{ErrorCode, Request, Response, RpcError};
pub use verbs::{Hello, HelloParams, HelloResult, PROTOCOL, Verb};
