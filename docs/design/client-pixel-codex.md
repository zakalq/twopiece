# Đề xuất giao diện client pixel — Codex

## Hướng nhìn

Màn hình game top-down trong một khung lớn, màu biển tối và đảo cát. HUD giữ stage, thời gian, năng lực ở phía trên; máu và số trái cây ở phía dưới. Form đầu phiên chọn tên, giới tính và địa chỉ WebSocket. WASD và phím mũi tên điều khiển nhân vật.

## Hình khối tạm

Cho tới khi có asset được cấp phép, nhân vật nam/nữ dùng cùng dáng pixel và màu áo khác nhau; quái, boss, rương và thuyền dùng các cụm hình chữ nhật nhỏ. Nhóm rương trong State nằm trên một thuyền trang trí ở giữa bản đồ vì protocol hiện chưa có entity thuyền. Ba bảng màu nền luân phiên theo stage; đây là lựa chọn trình bày để phân biệt map, không thay đổi luật chơi.

## Phạm vi

Client trình duyệt bằng Rust/WebAssembly, Canvas 2D và crate `shared` hiện có. Không thêm nhân vật, vật phẩm hay luật chơi; không dùng tài sản từ One Piece hoặc tác phẩm chưa cấp phép. Đây là đề xuất giao diện riêng của Codex để chủ dự án chọn/chỉnh.
