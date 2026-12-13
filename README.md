# Thiên Cơ 3099 · Lạc Vân Thành

Bản thử nhập vai 3D chơi đơn bằng Rust và Bevy. Gặp Vân Nhi bên cầu, đánh thức ba ấn ngọc theo thứ tự tùy chọn, rồi quay về gặp cô để hoàn thành nhiệm vụ. Cảnh, nhân vật và chuyển động được dựng bằng mã Rust. Trò chơi không cần máy chủ.

## Chơi trên Windows x64

Mở [Actions](https://github.com/nguyentrieu210/thien-co-3099/actions?query=branch%3Aprototype%2Flac-van), chọn lượt chạy thành công mới nhất, tải **Thien-Co-3099-Windows-x64**, giải nén rồi chạy **thien-co-3099.exe**. Bản thử chưa ký số. Phông chữ và mô hình đã nằm trong tệp thực thi. Giữ kèm OFL.txt khi phân phối.

| Thao tác | Phím |
|---|---|
| Đi và đổi hướng | WASD hoặc nhấp chuột trái lên mặt đất |
| Đến gần và tương tác | Nhấp vào Vân Nhi hoặc một ấn đang sáng |
| Nói chuyện hoặc kích hoạt ấn ở gần | F |
| Khinh công theo hướng đi | Space |
| Thu phóng và thay đổi độ cao góc nhìn | Con lăn chuột |
| Chơi lại | R |

## Phạm vi

Một khu vực nhỏ, một nhân vật trao nhiệm vụ và ba ấn. Có thể lội qua sông hoặc dùng khinh công. Ưu tiên thử góc máy, di chuyển và tương tác. Va chạm với lan can, cây và đồ trang trí chưa được mô phỏng. Chưa có chiến đấu, lưu tiến độ, âm thanh hay chế độ nhiều người.

## Phát triển

GitHub Actions biên dịch trên Windows và Ubuntu, chạy kiểm thử Rust và chụp hai khung hình Bevy trên Linux với Mesa và Xvfb. Tùy chọn `--capture` tự đặt cảnh và ghi `town.png`, `bridge.png` vào thư mục làm việc rồi thoát. Thời gian dựng hình bằng phần mềm trên CI không đại diện cho FPS trên máy người chơi.

Phông chữ [Be Vietnam Pro](https://github.com/google/fonts/tree/main/ofl/bevietnampro) của The Be Vietnam Pro Project Authors, giấy phép [SIL OFL 1.1](assets/OFL.txt).
