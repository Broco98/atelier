//! 진짜 데몬을 띄우고 socket으로 연결해 확인한다.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::{fs::PermissionsExt, net::UnixStream},
    process::{Child, Command, Output, Stdio},
};

use atelier_protocol::{CallError, Client, DataDir, ErrorCode, HelloResult, PROTOCOL};
use serde_json::{Value, json};
use tempfile::TempDir;

fn atelier(data_dir: &DataDir) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_atelier"));
    command.env("ATELIER_DATA_DIR", data_dir.root());
    command
}

fn call(data_dir: &DataDir, args: &[&str]) -> Output {
    atelier(data_dir).arg("call").args(args).output().unwrap()
}

/// 시험이 끝나면 함께 끝나는 데몬.
struct Running(Child);

impl Running {
    /// 데몬이 떴다고 알릴 때까지 기다린다.
    fn start(data_dir: &DataDir) -> Self {
        let mut child = atelier(data_dir)
            .arg("daemon")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let running = Self(child);
        assert!(line.starts_with("데몬이 떴습니다"), "받은 줄: {line:?}");
        running
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn temp() -> (TempDir, DataDir) {
    let temp = TempDir::new().unwrap();
    let data_dir = DataDir::new(temp.path().join("data"));
    (temp, data_dir)
}

#[test]
fn cli로_hello를_부르면_데몬이_답한다() {
    let (_temp, data_dir) = temp();
    let _daemon = Running::start(&data_dir);

    let output = call(&data_dir, &["hello"]);

    assert!(output.status.success(), "{output:?}");
    let answer: HelloResult = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer.protocol, PROTOCOL);
    assert_eq!(answer.version, env!("CARGO_PKG_VERSION"));
}

#[test]
fn 통신_번호가_다르고_모르는_필드가_있어도_hello는_통한다() {
    let (_temp, data_dir) = temp();
    let _daemon = Running::start(&data_dir);
    let mut client = Client::connect(&data_dir).unwrap();

    let answer = client.call("hello", json!({ "protocol": 999, "later": true }));

    assert_eq!(answer.unwrap()["protocol"], PROTOCOL);
}

#[test]
fn 모르는_동사는_거절하고_연결은_유지한다() {
    let (_temp, data_dir) = temp();
    let _daemon = Running::start(&data_dir);
    let mut client = Client::connect(&data_dir).unwrap();

    match client.call("agent.fly", json!({})) {
        Err(CallError::Refused(error)) => assert_eq!(error.code, ErrorCode::UnknownVerb as i32),
        other => panic!("거절해야 한다: {other:?}"),
    }

    client.call("hello", json!({})).unwrap();
}

#[test]
fn 깨진_줄에도_답하고_연결은_유지한다() {
    let (_temp, data_dir) = temp();
    let _daemon = Running::start(&data_dir);
    let mut stream = UnixStream::connect(data_dir.socket()).unwrap();
    stream
        .write_all(b"{\n{\"id\":7}\n{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"hello\"}\n")
        .unwrap();

    let answers: Vec<Value> = BufReader::new(stream)
        .lines()
        .take(3)
        .map(|line| serde_json::from_str(&line.unwrap()).unwrap())
        .collect();

    assert_eq!(answers[0]["error"]["code"], ErrorCode::Parse as i32);
    assert_eq!(
        answers[1]["error"]["code"],
        ErrorCode::InvalidRequest as i32
    );
    assert_eq!(answers[1]["id"], 7);
    assert_eq!(answers[2]["id"], 8);
    assert_eq!(answers[2]["result"]["protocol"], PROTOCOL);
}

#[test]
fn 같은_폴더에는_데몬이_하나만_뜬다() {
    let (_temp, data_dir) = temp();
    let _daemon = Running::start(&data_dir);

    let second = atelier(&data_dir).arg("daemon").output().unwrap();

    assert!(second.status.success(), "{second:?}");
    assert!(second.stdout.is_empty(), "{second:?}");
    assert!(call(&data_dir, &["hello"]).status.success());
}

#[test]
fn 데몬이_갑자기_죽어도_다시_뜬다() {
    let (_temp, data_dir) = temp();
    drop(Running::start(&data_dir));
    assert!(data_dir.socket().exists(), "죽은 데몬의 socket이 남는다");

    let _daemon = Running::start(&data_dir);

    assert!(call(&data_dir, &["hello"]).status.success());
}

#[test]
fn 데몬이_꺼져_있으면_cli가_알린다() {
    let (_temp, data_dir) = temp();

    let never_started = call(&data_dir, &["hello"]);
    drop(Running::start(&data_dir));
    let stopped = call(&data_dir, &["hello"]);

    for output in [never_started, stopped] {
        assert!(!output.status.success());
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(message.contains("데몬이 꺼져 있습니다"), "{message}");
    }
}

#[test]
fn 데이터_폴더와_socket은_나만_열_수_있다() {
    let (_temp, data_dir) = temp();
    let _daemon = Running::start(&data_dir);

    let mode = |path| fs::metadata(path).unwrap().permissions().mode() & 0o777;

    assert_eq!(mode(data_dir.root().to_path_buf()), 0o700);
    assert_eq!(mode(data_dir.socket()), 0o600);
}
