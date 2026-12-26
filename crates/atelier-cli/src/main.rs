use std::{error::Error, io, process::ExitCode};

use atelier_daemon::Daemon;
use atelier_protocol::{Client, DataDir};
use clap::{Parser, Subcommand};
use serde_json::Value;

#[derive(Parser)]
#[command(name = "atelier", version, about = "아틀리에")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 데몬을 이 터미널에서 돌린다
    Daemon,
    /// 데몬의 동사 하나를 부르고 답을 JSON으로 찍는다
    Call {
        /// 동사의 이름. 예: hello
        verb: String,
        /// 함께 보낼 값
        #[arg(default_value = "{}")]
        params: String,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
    let data_dir = DataDir::from_env()?;
    match command {
        Command::Daemon => daemon(&data_dir),
        Command::Call { verb, params } => call(&data_dir, &verb, &params),
    }
}

fn daemon(data_dir: &DataDir) -> Result<(), Box<dyn Error>> {
    let Some(daemon) = Daemon::open(data_dir)? else {
        eprintln!("데몬이 이미 떠 있습니다: {}", data_dir.root().display());
        return Ok(());
    };
    println!("데몬이 떴습니다: {}", data_dir.root().display());
    daemon.serve();
    Ok(())
}

fn call(data_dir: &DataDir, verb: &str, params: &str) -> Result<(), Box<dyn Error>> {
    let params: Value =
        serde_json::from_str(params).map_err(|error| format!("JSON이 아닙니다: {error}"))?;
    let mut client = Client::connect(data_dir).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => {
            "데몬이 꺼져 있습니다. `atelier daemon`으로 켜세요.".to_string()
        }
        _ => format!("데몬에 연결하지 못했습니다: {error}"),
    })?;
    let result = client.call(verb, params)?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
