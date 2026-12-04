# Thiết kế game

## Đã chốt (chủ dự án)

- Thể loại: sinh tồn đánh bầy quái, lối chơi kiểu "pokesurvi". Pixel 2D. Chủ đề hải tặc.
- Hiện là bản thử nghiệm.
- Người mới đều dùng chung một loại nhân vật, nam hoặc nữ. Skin làm sau.
- Sau một khoảng thời gian thì đổi map, quái và boss mạnh dần.
- Năng lực đến từ "trái năng lực":
  - Trái thường: lấy từ rương trên thuyền trong phiên chơi.
  - Trái hiếm: hạ boss đang giữ năng lực đó khi trong tay có một trái cây; năng lực nhập vào trái ấy.
- Model nhân vật, vật phẩm: lấy từ nguồn mở có giấy phép dùng lại.

- Có sảnh menu, phần cài đặt chỉnh âm thanh, và thoát game.

## Kỹ năng (chủ dự án chốt 2026-12-04)

- Chưa có trái: học được 5 kỹ năng cơ bản: 3 loại "ý chí" (quan sát, vũ trang, bá vương), kiếm, súng.
- Ăn trái năng lực: thêm nhánh kỹ năng của trái.
- Lên cấp: ngẫu nhiên 3 kỹ năng, chọn đúng 1 để tăng.
- Kỹ năng tối đa 5 cấp; riêng 3 ý chí tối đa 7 cấp, từ cấp 5 là cao cấp.
- Trái năng lực có 3 loại (biến hình, tự nhiên, siêu nhân) và có cấp bậc.
- Cây kỹ năng phải mở rộng được: sau này chia trường phái cho cả kiếm và súng.
- Đồ họa pixel nhìn từ trên, rậm cây cỏ, nhân vật to rõ.

## Ràng buộc nội dung

Không dùng tên, nhân vật, trái ác quỷ, hình, nhạc của One Piece hay tác phẩm khác chưa được cấp phép.
Tên trái năng lực là tên tự đặt.

## Claude tạm đặt, chờ chủ dự án duyệt

- Góc nhìn từ trên xuống; một phòng chung, tối đa 8 người; chạy trên trình duyệt.
- Mỗi map 60 giây (để dễ thử); boss ra ở giây 20.
- Mỗi người giữ một năng lực; mở rương khi đã có năng lực thì được trái cây thường.
- Người đánh đòn cuối vào boss mới được nhận năng lực.
- Chết thì chờ; cả phòng chết thì chơi lại từ map 1.
- Tự động đánh quái gần nhất.

### Kỹ năng: số liệu và luật tạm đặt

- "Haki" là tên của One Piece nên game gọi là "Ý chí" (tên hiển thị có thể đổi).
- Kinh nghiệm: quái 1, boss 20, mọi người còn sống đều nhận. Lên cấp cần 5 x cấp hiện tại. Mỗi cấp 1 điểm.
- Chọn kỹ năng không dừng game. Chết cả phòng thì mất cấp và kỹ năng. Đổi trái thì giữ cấp nhánh trái.
- Kỹ năng chủ động tự tung theo hồi chiêu.
- Quan sát: giảm 5% sát thương nhận mỗi cấp; cao cấp: chạy nhanh thêm 15%.
- Vũ trang: tăng 10% sát thương mỗi cấp; cao cấp: đòn thường lan.
- Bá vương: nổ quanh người, hồi 6s; cao cấp: đẩy lùi quái.
- Kiếm: chém lan tầm gần, hồi 1.5s. Súng: bắn một mục tiêu tầm xa, hồi 1.2s.
- Nhánh trái: đòn mạnh (2s), nổ quanh người (5s), thân thể (bị động theo loại: biến hình +tốc độ, tự nhiên -sát thương nhận, siêu nhân +sát thương).
- Loại trái: Lốc Xoáy = biến hình, Đá Tảng = siêu nhân, Than Hồng và Sấm Ngầm = tự nhiên.
- Cấp bậc: Thường (3 trái từ rương), Hiếm (Sấm Ngầm), Huyền thoại (chưa có trái nào).
