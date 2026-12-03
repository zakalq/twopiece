# Đề xuất bối cảnh & hệ thống asset pixel 2D — Antigravity

## 1. Ý tưởng tổng quan

Bối cảnh hải tặc phiêu lưu phong cách **pixel 2D nhìn từ trên xuống (top-down)**, lấy chuẩn ô gốc **16x16 px** (nhân vật 16x18 hoặc 24x32 px) để khi hiển thị trên trình duyệt ở tỉ lệ nguyên `2x` (`32x32` đến `48x64` px) khớp với kích thước va chạm `TOUCH = 24.0` và bản đồ `1600x1200` trong `shared/src/physics.rs` & `server/src/room.rs`.

Toàn bộ tài nguyên đều lấy từ các dự án mở có giấy phép rõ ràng (**CC0 1.0** ưu tiên hàng đầu, bổ sung **CC-BY 3.0 / CC-BY 4.0**), 100% nguyên bản, không rip từ game/anime và không dùng bất kỳ hình tượng nào của One Piece hay tác phẩm chưa cấp phép.

## 2. Phác thảo bố cục & 3 map nền

Theo `server/src/room.rs`, người chơi xuất hiện ở tâm map `(800, 600)` và 3 rương đặt trên boong tàu ở `(680, 500)`, `(800, 500)`, `(920, 500)`.

- **Khu vực trung tâm (Tàu hải tặc):**
  - Cung cấp cả **tile boong gỗ tàu** (ghép thành mặt boong rộng ở giữa map để 3 rương nằm tự nhiên trên boong) và **sprite tàu hải tặc nhìn từ trên** (dùng làm tàu chính hoặc tàu nền/trang trí quanh vùng nước).
- **Map 1 (`stage = 1`) — Vịnh Đảo Cát (Tropical Harbor):**
  - Nước biển xanh ngọc, bãi cát vàng, cỏ nhiệt đới và cầu gỗ/boong tàu. Tông sáng, dễ làm quen.
- **Map 2 (`stage = 2`) — Bến Đá Biển Bão (Stormy Stone Cove):**
  - Biển xanh thẫm, nền đá ẩm/di tích cảng cũ, ván gỗ tối màu. Tông lạnh, tăng cảm giác nguy hiểm.
- **Map 3 (`stage >= 3`) — Đảo Dung Nham / Pháo Đài Ngục (Volcanic Stronghold):**
  - Đá đen núi lửa, khe dung nham đỏ cam, sàn ngục tối. Tông nóng tương phản cao cho giai đoạn quái mạnh.

## 3. Danh mục asset dự kiến trong `assets/`

```text
assets/
├── CREDITS.md                  # Mỗi file một dòng: File | URL | Tác giả | Giấy phép
├── characters/                 # Nhân vật nam & nữ (đứng + đi, nền trong suốt)
├── enemies/                    # 3–5 loại quái thường (xương, slime, nhện/sinh vật, quái biển/hầm ngục)
├── bosses/                     # 2–3 mẫu boss kích thước lớn / nổi bật
├── props/                      # Rương (đóng/mở), tàu hải tặc, vật phẩm kho báu
├── fruits/                     # 5 trái cây phân biệt rõ màu & hình dáng:
│   ├── whirlwind.png           # Lốc Xoáy (tông xanh ngọc / gió)
│   ├── boulder.png             # Đá Tảng (tông nâu đất / vỏ cứng)
│   ├── ember.png               # Than Hồng (tông đỏ cam / lửa)
│   ├── deep_thunder.png        # Sấm Ngầm (tông tím vàng / hiếm, boss rơi)
│   └── plain.png               # Trái thường (tông đỏ tươi / táo cơ bản)
└── maps/                       # Tileset & nền cho ít nhất 3 map (map1_*, map2_*, map3_*)
```

## 4. Nguồn mở đề xuất (CC0 & CC-BY)

| Hạng mục | Gói nguồn | Tác giả | Giấy phép |
|----------|-----------|---------|-----------|
| Nhân vật nam/nữ (đứng, đi) | OpenGameArt — *Twelve 16x18 RPG character sprites* | Antifarea | CC-BY 3.0 |
| Nhân vật hải tặc nam/nữ (dự phòng 24x32) | OpenGameArt — *Edited and Extended 24x32 Character Pack* | Svetlana Kushnariova, diamonddmgirl | OGA-BY 3.0 / CC-BY 3.0 |
| Quái thường & Boss | OpenGameArt — *10 More Fantasy RPG enemies (plus a boss)* | Antifarea | CC-BY 3.0 |
| Quái xương (đứng, đi) | OpenGameArt — *16x16 Skeleton* | Berdi | CC-BY 4.0 |
| Quái nhỏ động (slime/nhện) | OpenGameArt — *16x16 Animated Critters* | patvanmackelberg | CC0 1.0 |
| Tàu hải tặc nhìn từ trên | OpenGameArt — *War on Water: GFX* | yd | CC0 1.0 |
| Rương, quái ngục, nền Map 3 | Kenney — *Tiny Dungeon* | Kenney | CC0 1.0 |
| Nền Map 1 & Map 2, boong gỗ | Kenney — *Roguelike/RPG Pack* | Kenney | CC0 1.0 |
| Nền Map 3 (hang/dung nham) | Kenney — *Roguelike Caves & Dungeons* | Kenney | CC0 1.0 |
| Nền nước/cát/cỏ 16x16 | OpenGameArt — *16x16 Tileset: Water, Grass and Sand* | Demetrius | CC0 1.0 |
| 5 loại trái cây 16x16 | OpenGameArt — *16x16 Food* | ARoachIFoundOnMyPillow | CC0 1.0 |
| Kho báu / rương bổ sung | OpenGameArt — *Gold treasure icons 16x16* | Bonsaiheldin | CC0 1.0 |

## 5. Ưu / nhược điểm

- **Ưu điểm:**
  - Phần lớn là **CC0 1.0** (8/12 gói), còn lại là **CC-BY 3.0 / 4.0** rõ ràng — an toàn pháp lý tuyệt đối.
  - Cùng hệ pixel nhỏ 16x16 / 16x18 nên nhân vật, quái, rương, trái cây và nền map đồng nhất phong cách khi phóng `2x` trên canvas.
  - Có sẵn đủ animation đứng/đi cho nhân vật, nhiều mẫu quái & boss, tách riêng 5 trái cây dễ phân biệt bằng cả hình dáng lẫn màu sắc.
- **Nhược điểm:**
  - Ghép từ nhiều tác giả mở nên bảng màu giữa nhân vật/quái (Antifarea) và nền (Kenney) cần chọn lọc kỹ khi trích xuất để giữ độ tương phản tốt giữa thực thể và nền.
  - Chưa có sprite hiệu ứng chiêu thức riêng cho từng trái (có thể bổ sung đợt 2 nếu Claude/Codex cần).
