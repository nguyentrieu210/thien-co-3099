# Thiên Cơ 3099 · Lạc Vân Thành 0.5.1

Bản chơi thử 3D một người bằng Rust và Bevy. Gặp Vân Nhi bên cầu, đánh thức ba ấn ngọc theo thứ tự tùy chọn, rồi quay về gặp cô. Mỗi ấn làm sáng thêm một vòng trên cổng tháp. Trò chơi hoạt động ngoại tuyến.

## Chơi trên Windows x64

Mở [Actions](https://github.com/nguyentrieu210/thien-co-3099/actions?query=branch%3Aprototype%2Flac-van), chọn lượt chạy thành công mới nhất, tải **Thien-Co-3099-Windows-x64**, giải nén rồi chạy **thien-co-3099.exe**. Giữ kèm OFL.txt khi phân phối. Bản thử chưa ký số.

Windows mặc định dùng DirectX 12. Bản 0.5.1 tự chọn chế độ tương thích cho GPU tích hợp hoặc GPU phần mềm trên Windows: giảm texture lúc chạy xuống tối đa 1024 pixel mỗi chiều, giảm hạt và tắt HDR/bloom/bóng đổ. GPU rời giữ đồ họa cao; `--high` cho phép chọn đồ họa cao thủ công (không khuyến nghị trên GPU yếu). File GLB và texture 2K/4K nguyên gốc vẫn giữ nguyên. Nếu màn hình nháy hoặc mất nhân vật, đóng game bằng **Alt+F4**. Đổi tên tệp thực thi thành **Thien-Co-Vulkan.exe** để dùng Vulkan với cảnh nhẹ hơn. Tên tệp cần giữ chữ Vulkan. Tùy chọn dòng lệnh `--simple` giảm hiệu ứng trên backend hiện tại. Tùy chọn `--vulkan` chọn Vulkan. Thông tin khởi động và lỗi nghiêm trọng được ghi vào Lac-Van.log cạnh tệp thực thi nếu thư mục cho phép ghi.

| Thao tác | Phím |
|---|---|
| Đi và đổi hướng | WASD hoặc nhấp chuột trái lên mặt đất |
| Đến gần và tương tác | Nhấp vào Vân Nhi hoặc một ấn đang sáng |
| Nói chuyện hoặc kích hoạt ấn ở gần | F |
| Khinh công theo hướng đi | Space |
| Kiếm khí (hiệu ứng thử nghiệm, hồi 2,4 giây) | Q |
| Thu phóng và thay đổi độ cao góc nhìn | Con lăn chuột |
| Bật hoặc tắt nhạc | M |
| Giảm hoặc tăng âm lượng nhạc | Phím trừ hoặc phím bằng ở hàng số |
| Bật hoặc tắt hiệu ứng âm thanh | N |
| Chơi lại | R |

## Hình ảnh và âm nhạc

Cảnh chiều có mây, sương trên núi, dòng sông, hoa đào, guồng nước và đèn lồng. Mã WGSL trong `src/ink.wgsl` tô màu theo vị trí, thời gian và góc nhìn. Bản mặc định sử dụng HDR/AgX, bloom, ánh sáng phụ và bóng đổ thời gian thực; bản nhẹ tắt các hiệu ứng này và FXAA. Vật liệu Blender có 8 texture màu gốc tự sinh, 4K cho đá granite và 2K cho các bề mặt còn lại. Phím Q tạo vòng kiếm khí, ba cung sáng và 48 hạt sáng; chưa có sát thương hay hệ thống chiến đấu. Cảnh tĩnh 3D, thành trì, nhà phố, cầu, đèn, cây cối, đường lát đá và guồng nước sử dụng GLB xuất từ Blender. Nhân vật chính và Vân Nhi sử dụng mô hình Blender có skin, 24 khớp xương mỗi nhân vật và trang phục nhiều lớp. Bevy chuyển giữa animation Idle, Run, Qinggong của nhân vật chính và Idle, Greet của Vân Nhi theo trạng thái gameplay. Hiệu ứng nhiệm vụ, cánh hoa, nước và bầu trời tiếp tục dùng Rust/WGSL.

Nhạc nền **Gió qua cầu Ngọc** dài 60 giây, tiết tấu 80 BPM, giai điệu mô phỏng tiếng sáo và dây gảy. Bản nhạc cùng bảy hiệu ứng được tổng hợp từ `score.mjs`, không cần dịch vụ âm thanh bên ngoài. Nghe bản WAV trong mục **Lac-Van-OST** trên GitHub Actions.

## Asset 3D từ Blender

Thế giới Lạc Vân Thành, guồng nước, đèn ngọc và hai nhân vật được dựng bằng Blender, xuất GLB và nhúng trực tiếp vào EXE. Mở các file `.blend` trong `art/source/` để chỉnh sửa, gồm `thien_co_hero.blend` và `van_nhi.blend` cho nhân vật và animation. Sau khi lưu, chạy `powershell -NoProfile -ExecutionPolicy Bypass -File tools/blender/build.ps1` để cập nhật model trong game. Xem [hướng dẫn pipeline](art/README.md). Không cần cài Blender để chơi.

## Phát triển

Dùng Node.js 22 trở lên để chạy `node score.mjs` trước khi biên dịch. Lệnh này tạo ngân hàng âm thanh trong `assets/sound`. Cargo nhúng âm thanh, shader và phông chữ vào tệp thực thi. Dùng `cargo +stable build --locked` và `cargo +stable test --locked` với Rust stable. Linux cần ALSA, X11 và Vulkan.

GitHub Actions kiểm tra DirectX 12 ở chế độ tương thích trên Windows và Vulkan ở cả chế độ cao lẫn nhẹ trên Linux bằng các khung hình do game tạo khi chạy với `--capture`. Kiểm tra bao gồm cấu trúc GLB, skin và animation, chọn trạng thái đứng/chạy/khinh công khi render, so sánh ảnh bật/tắt mô hình để xác nhận nhân vật và môi trường thực sự được render, kiểm tra ảnh kiếm khí và tín hiệu âm thanh qua thiết bị ảo Linux. Các kết quả này không đo FPS trên máy thật.

## Phạm vi

Một khu vực nhỏ, một nhân vật trao nhiệm vụ và ba ấn. Chưa có chiến đấu, lưu tiến độ, âm thanh lời thoại hay chế độ nhiều người. Chưa mô phỏng va chạm với lan can, cây và đồ trang trí.

Phông chữ [Be Vietnam Pro](https://github.com/google/fonts/tree/main/ofl/bevietnampro) của The Be Vietnam Pro Project Authors, giấy phép [SIL OFL 1.1](assets/OFL.txt).