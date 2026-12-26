use std::{
    fs::{self, DirBuilder, File, Permissions, TryLockError},
    io::{self, BufRead, BufReader, Write},
    os::unix::{
        fs::{DirBuilderExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    thread,
    time::Duration,
};

use atelier_protocol::DataDir;

use crate::dispatch;

/// 연결을 받을 준비가 끝난 데몬.
pub struct Daemon {
    listener: UnixListener,
    // 데몬이 사는 동안 쥐고 있는다. 데몬이 죽으면 운영체제가 푼다.
    _lock: File,
}

impl Daemon {
    /// 데이터 폴더를 차지하고 socket을 연다. 다른 데몬이 이미 쓰고 있으면 `None`이다.
    pub fn open(data_dir: &DataDir) -> io::Result<Option<Self>> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(data_dir.root())?;

        let lock = File::create(data_dir.lock())?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(error)) => return Err(error),
        }

        // 잠금을 얻었으므로 남아 있는 socket은 죽은 데몬의 것이다.
        let socket = data_dir.socket();
        match fs::remove_file(&socket) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let listener = UnixListener::bind(&socket)?;
        fs::set_permissions(&socket, Permissions::from_mode(0o600))?;

        Ok(Some(Self {
            listener,
            _lock: lock,
        }))
    }

    /// 프로세스가 끝날 때까지 연결을 받는다.
    pub fn serve(self) {
        for stream in self.listener.incoming() {
            let stream = match stream {
                Ok(stream) => stream,
                Err(error) => {
                    eprintln!("연결을 받지 못했습니다: {error}");
                    // 열린 파일이 한도에 닿으면 곧바로 또 실패한다. 닫힐 틈을 준다.
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
            };
            thread::spawn(move || {
                if let Err(error) = talk(stream) {
                    eprintln!("연결이 끊겼습니다: {error}");
                }
            });
        }
    }
}

fn talk(stream: UnixStream) -> io::Result<()> {
    let mut writer = stream.try_clone()?;
    for line in BufReader::new(stream).lines() {
        let mut answer = serde_json::to_string(&dispatch::answer(&line?))?;
        answer.push('\n');
        writer.write_all(answer.as_bytes())?;
    }
    Ok(())
}
