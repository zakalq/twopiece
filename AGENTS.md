# Văn phòng chung — zakalq

Game viết bằng Rust. Ba agent cùng làm trong một thư mục, mỗi agent một khu vực.

## Phân vai

| Agent | Việc | Được sửa |
|-------|------|----------|
| Claude Code | Backend; trao đổi ý tưởng game với chủ dự án | `server/`, `migrations/`, `shared/`, `tests/`, `Dockerfile`, `Cargo.toml` gốc, `docs/GDD.md` |
| Codex | Frontend | `client/` |
| Antigravity | Model & bối cảnh, lấy từ các dự án mở | `assets/` |
| Cả ba | Đề xuất giao diện & bối cảnh | `docs/design/`, `docs/BOARD.md` |

## Luật

1. Đầu phiên: đọc `docs/GDD.md` (game là gì) và `docs/BOARD.md` (ai đang làm gì).
2. Chỉ sửa trong khu vực của mình. Cần đổi chỗ của người khác: ghi yêu cầu vào `docs/BOARD.md`.
3. `shared/` (protocol, physics) là hợp đồng giữa backend và frontend. Claude sửa; đổi protocol thì báo Codex trên BOARD.
4. Ý tưởng và luật chơi do chủ dự án quyết. Chưa có trong GDD thì hỏi, đừng tự bịa.
5. Giao diện & bối cảnh: mỗi agent viết đề xuất riêng ở `docs/design/<chủ-đề>-<tên-agent>.md`, không sửa bài của nhau. Chủ dự án chọn.
6. Asset: chỉ lấy loại có giấy phép cho phép dùng lại (CC0, CC-BY, MIT, Apache...). Không rõ giấy phép thì không lấy. Mỗi asset một dòng trong `assets/CREDITS.md`.
7. Xong việc: cập nhật `docs/BOARD.md` (đã làm gì, đã kiểm tra thế nào, ai cần biết).
