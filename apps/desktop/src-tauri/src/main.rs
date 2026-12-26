fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("앱을 띄우지 못했습니다");
}
