# Luma 1.1.0 — Linux Mint 22 Cinnamon

Bản `.deb` cho máy Intel/AMD 64-bit, Mint 22.x (Ubuntu 24.04). Không dùng bộ cài Windows `.exe` trên Linux.

## Cài đặt

Mở Terminal tại thư mục chứa file đã tải:

```sh
sudo apt install ./luma_1.1.0_mint22_amd64.deb
```

APT tải các thư viện cần thiết; sau đó mở **Luma** từ menu ứng dụng. Không cần cài Rust hoặc Node.js để nghe nhạc. Có thể kiểm tra file tải bằng `sha256sum -c SHA256SUMS.txt`.

## USB DAC và Purist

1. Cắm USB DAC trước khi mở Luma.
2. Vào **Settings → Phát nhạc → Thiết bị cho Purist**. Bấm **Làm mới thiết bị** nếu vừa cắm DAC.
3. Chọn đúng DAC, bật **Purist Mode**, rồi lưu cài đặt và phát nhạc.
4. Xem trạng thái **ALSA Purist**, sample rate và độ sâu bit. `Bit-perfect` chỉ được báo cho nguồn lossless khi đường PCM giữ định dạng gốc.

Purist mở ALSA `hw:CARD=...,DEV=...` trực tiếp; không qua mixer PipeWire/PulseAudio, không resample hoặc tự fallback. Volume phần mềm, EQ, Crossfade và Automix được bỏ qua; điều chỉnh âm lượng trên DAC/amp trước khi phát. Số nguyên PCM được giữ nguyên, có thể thêm bit 0 khi DAC dùng container 32-bit cho nguồn 24-bit. Chuyển bài khác sample rate sẽ mở lại thiết bị.

Nếu báo **thiết bị bận**, chọn loa máy/đầu ra khác trong **System Settings → Sound**, đóng ứng dụng khác đang phát qua DAC rồi thử lại. Luma không tự dừng dịch vụ âm thanh hệ thống. Nếu DAC không nhận sample rate/kênh/định dạng, Luma dừng và báo lỗi. Tắt Purist để dùng đầu ra hệ thống có chuyển đổi định dạng. Khi rút DAC hoặc gặp xrun, Luma dừng; cắm lại rồi phát lại.

Purist áp dụng cho PCM, không bao gồm DSD native/DoP. Nhạc lossy hoặc FLAC chuyển từ nguồn lossy không trở thành lossless gốc.

## Dữ liệu và tích hợp Linux

- Hồ sơ mặc định: `~/.config/Luma-Rust`; nhạc: `~/Music/Luma` hoặc thư mục đã chọn. Gỡ gói không xóa thư viện nhạc hay hồ sơ.
- OAuth lưu qua Login Keyring (`secret-tool`), không ghi token dạng rõ vào file cấu hình. Nếu Keyring bị khóa, mở khóa trong Passwords and Keys. Cần đăng nhập Google/Spotify lại trên máy Linux, không chép blob DPAPI từ Windows.
- Media keys dùng MPRIS; khay hệ thống dùng AppIndicator. Rich Presence kết nối Discord desktop qua Unix socket.
- FFmpeg và yt-dlp dùng gói hệ thống do APT cài. Chức năng tải nhạc tùy thuộc phiên bản/capability yt-dlp của hệ thống; phát file local không cần kết nối mạng.

## Gỡ cài đặt

```sh
sudo apt remove luma
```

## Build và phạm vi kiểm chứng

Xem workflow `.github/workflows/linux-mint-release.yml`. CI Ubuntu 24.04 biên dịch Rust, chạy kiểm thử PCM/ALSA null, cài `.deb`, kiểm tra WebKitGTK thật và gỡ gói trong môi trường riêng. ALSA null xác minh logic đàm phán/ghi PCM; không thay thế thử nghe, kiểm tra USB hay đo bit-perfect trên DAC vật lý. Chưa xác minh tài khoản OAuth/Discord thật và từng mẫu USB DAC trong CI.

Bản 1.1.0 đã đạt 42 kiểm thử Rust và 12 kiểm tra ứng dụng sau khi cài, bao gồm Purist từ chối plugin và dừng khi DAC không mở được. Kiểm tra gỡ gói/giữ hồ sơ cũng đạt. File cài đã kiểm chứng ở artifact của [run 46932311264](https://github.com/hoangquann147/luma-music/actions/runs/46932311264/artifacts/15632929659). Trạng thái run có thể hiện failure ở bước đăng Release: API trả `403 Resource not accessible by integration`; build và kiểm tra bản cài đã thành công. Các lần push tiếp theo tạo artifact; đăng Release là tùy chọn thủ công sau khi quyền tích hợp được xử lý.
