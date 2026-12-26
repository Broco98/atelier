//! 화면이 쓰는 TypeScript 타입을 만들고, 저장소의 파일이 최신인지 본다.

use std::{env, fs, path::Path};

use atelier_protocol::{Hello, HelloParams, HelloResult, PROTOCOL, Verb};
use ts_rs::{Config, TS};

fn declare<T: TS>(config: &Config) -> String {
    let docs = T::docs().unwrap_or_default();
    format!("{docs}export {}\n\n", T::decl(config))
}

fn verb<V: Verb<Params: TS, Result: TS>>(config: &Config) -> String {
    format!(
        "  {:?}: {{ params: {}; result: {} }};\n",
        V::NAME,
        V::Params::name(config),
        V::Result::name(config)
    )
}

#[test]
fn typescript_타입이_최신이다() {
    let config = Config::default();
    let generated = [
        "// `pnpm protocol`이 만든 파일이다. 손으로 고치지 않는다.\n\n".to_string(),
        format!("export const PROTOCOL = {PROTOCOL};\n\n"),
        declare::<HelloParams>(&config),
        declare::<HelloResult>(&config),
        "export type Verbs = {\n".to_string(),
        verb::<Hello>(&config),
        "};\n".to_string(),
    ]
    .concat();

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop/src/protocol.gen.ts");
    if env::var_os("ATELIER_WRITE_PROTOCOL").is_some() {
        fs::write(&file, &generated).unwrap();
    }
    let saved = fs::read_to_string(&file).unwrap_or_default();
    assert!(
        saved == generated,
        "protocol.gen.ts가 낡았다. `pnpm protocol`을 돌린다."
    );
}
