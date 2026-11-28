// Lõi Rust của app: khởi tạo Tauri cùng hai plugin dùng để lưu file.
// - dialog: hộp thoại "Lưu thành..." của hệ thống (Android: ACTION_CREATE_DOCUMENT)
// - fs:     ghi dữ liệu vào địa chỉ content:// mà hộp thoại trả về
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng Tauri");
}
