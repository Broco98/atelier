use std::{
    fmt,
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
};

use serde_json::Value;

use crate::{DataDir, Request, Response, RpcError};

/// 데몬과의 연결 하나.
pub struct Client {
    stream: BufReader<UnixStream>,
    last_id: u64,
}

impl Client {
    pub fn connect(data_dir: &DataDir) -> io::Result<Self> {
        Ok(Self {
            stream: BufReader::new(UnixStream::connect(data_dir.socket())?),
            last_id: 0,
        })
    }

    /// 동사 하나를 부르고 답을 기다린다.
    pub fn call(&mut self, verb: &str, params: Value) -> Result<Value, CallError> {
        self.last_id += 1;
        let mut line = serde_json::to_string(&Request::new(self.last_id, verb, params))
            .map_err(io::Error::from)?;
        line.push('\n');
        self.stream.get_mut().write_all(line.as_bytes())?;

        let mut answer = String::new();
        if self.stream.read_line(&mut answer)? == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
        }
        let response: Response = serde_json::from_str(&answer).map_err(io::Error::from)?;
        response.into_result().map_err(CallError::Refused)
    }
}

#[derive(Debug)]
pub enum CallError {
    /// 연결이 끊겼거나 답을 읽지 못했다.
    Connection(io::Error),
    /// 데몬이 거절했다.
    Refused(RpcError),
}

impl From<io::Error> for CallError {
    fn from(error: io::Error) -> Self {
        Self::Connection(error)
    }
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connection(error) => write!(f, "데몬과 연결이 끊겼습니다: {error}"),
            Self::Refused(error) => write!(f, "{} ({})", error.message, error.code),
        }
    }
}

impl std::error::Error for CallError {}
