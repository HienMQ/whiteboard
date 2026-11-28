// Ẩn cửa sổ console trên Windows ở bản release (chỉ ảnh hưởng bản desktop).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    math_whiteboard_lib::run()
}
