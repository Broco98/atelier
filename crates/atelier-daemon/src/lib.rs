//! 데몬. socket으로 연결을 받아 동사를 실행한다.

mod dispatch;
mod server;

pub use server::Daemon;
