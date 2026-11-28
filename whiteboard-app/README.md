# Bảng trắng Toán (Android)

App Android viết bằng **Rust + Tauri 2**: giao diện bảng trắng (vẽ tay, hình, bút laze, gõ công thức LaTeX bằng MathLive, xuất PNG/JPG/SVG/PDF, lưu/mở .json, xuất .tex). Chạy hoàn toàn offline, các thư viện (MathJax, MathLive, jsPDF) đã nằm trong `dist/vendor/`.

## Cấu trúc

```
app-icon.png               icon gốc (1024x1024), CI sẽ sinh toàn bộ icon từ file này
dist/                      giao diện web (index.html + vendor/)
src-tauri/
  src/lib.rs               lõi Rust: khởi tạo Tauri + plugin dialog, fs
  tauri.conf.json          cấu hình app (tên, identifier com.gyther.mathboard)
  capabilities/default.json  quyền: dialog:allow-save, fs:allow-write-file
.github/workflows/android.yml  build APK tự động
```

Lưu file trên điện thoại: app mở hộp thoại "Lưu thành..." của Android (dialog plugin), rồi Rust ghi dữ liệu vào đường dẫn `content://` đã chọn (fs plugin). Mở file `.json` dùng ô chọn file của hệ thống.

## Cách 1: build bằng GitHub Actions (không cần cài gì)

1. Tạo repo GitHub, đẩy toàn bộ thư mục này lên nhánh `main`.
2. Vào tab **Actions** → **Build Android APK** → **Run workflow** (lần đầu mất khoảng 15–25 phút vì phải biên dịch `tauri-cli`; các lần sau nhanh hơn nhờ cache).
3. Khi xong, tải artifact **MathBoard-apk** → giải nén ra `MathBoard.apk` → chép vào điện thoại và cài (cho phép "cài app từ nguồn không rõ").

APK build cho **arm64** (hầu hết điện thoại hiện nay). Cần thêm máy cũ 32-bit thì đổi `--target aarch64` thành `--target aarch64 --target armv7` trong workflow và thêm `armv7-linux-androideabi` vào `targets`.

### Giữ chữ ký ổn định để cập nhật đè app
Mặc định mỗi lần build tạo khóa ký tạm, nên cài bản mới đè lên bản cũ sẽ bị từ chối (phải gỡ bản cũ, mất dữ liệu bảng chưa lưu ra file). Để tránh, tạo khóa một lần:

```bash
keytool -genkeypair -keystore ks.jks -alias key -keyalg RSA -keysize 2048 -validity 10000 \
  -storepass MAT_KHAU -keypass MAT_KHAU -dname "CN=MathBoard"
base64 -w0 ks.jks      # (macOS: base64 -i ks.jks)
```
Rồi vào **Settings → Secrets and variables → Actions** thêm 2 secret:
- `ANDROID_KEYSTORE_BASE64`: chuỗi base64 ở trên
- `ANDROID_KEYSTORE_PASSWORD`: `MAT_KHAU` (alias phải là `key`, mật khẩu khóa trùng mật khẩu kho)

Hãy sao lưu file `ks.jks` ở nơi an toàn.

## Cách 2: build trên máy bạn

Cần: Rust (rustup), Android Studio (SDK + NDK), JDK 17, và đặt biến `ANDROID_HOME`, `NDK_HOME`, `JAVA_HOME`.

```bash
rustup target add aarch64-linux-android
cargo install tauri-cli --version "^2" --locked
cargo tauri icon app-icon.png
cargo tauri android init
cargo tauri android build --apk --target aarch64
```
APK chưa ký nằm trong `src-tauri/gen/android/app/build/outputs/apk/`; ký bằng `apksigner` (xem bước "Sign APK" trong workflow). Để chạy thử nhanh trên máy thật/giả lập: `cargo tauri android dev`.

## Chạy thử trên máy tính

```bash
cargo tauri icon app-icon.png
cargo tauri dev
```

## Cử chỉ trên điện thoại

- Một ngón: vẽ / dùng công cụ đang chọn. Công cụ bàn tay: kéo bảng.
- **Hai ngón: thu phóng và di chuyển bảng** (nét đang vẽ dở bị hủy).
- Công cụ chọn: chạm đúp vào công thức/chữ để sửa.
- Nút mũi tên ở cuối hàng công cụ: thu gọn/mở rộng thanh công cụ.
- Bảng tự lưu khi thoát app; dùng **Tệp → Lưu bảng** để giữ bản .json lâu dài.
