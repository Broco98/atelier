use std::{
    env, io,
    path::{Path, PathBuf},
};

/// 데몬 하나가 쓰는 폴더. 데몬과 부르는 쪽이 같은 자리에서 socket을 찾게 한다.
#[derive(Debug, Clone)]
pub struct DataDir(PathBuf);

impl DataDir {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self(root.into())
    }

    /// `ATELIER_DATA_DIR`가 있으면 그 폴더, 없으면 홈 아래의 정해진 폴더.
    /// 개발 빌드는 설치본과 부딪히지 않게 다른 폴더를 쓴다.
    pub fn from_env() -> io::Result<Self> {
        if let Some(root) = env::var_os("ATELIER_DATA_DIR").filter(|root| !root.is_empty()) {
            return Ok(Self::new(root));
        }
        let name = if cfg!(debug_assertions) {
            ".atelier-v2-dev"
        } else {
            ".atelier-v2"
        };
        env::home_dir()
            .map(|home| Self(home.join(name)))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "홈 폴더를 찾지 못했습니다"))
    }

    pub fn root(&self) -> &Path {
        &self.0
    }

    pub fn socket(&self) -> PathBuf {
        self.0.join("daemon.sock")
    }

    pub fn lock(&self) -> PathBuf {
        self.0.join("daemon.lock")
    }
}
