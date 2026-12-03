# Hướng dẫn quy cách sprite & tile trong `assets/`

Tất cả file đều là **PNG nền trong suốt** (pixel art, khuyến nghị render `image-rendering: pixelated` / nearest-neighbor).
Toàn bộ giấy phép (CC0 1.0 và CC-BY 3.0) ghi chi tiết từng file trong `assets/CREDITS.md`.

## 1. Nhân vật người chơi (`assets/characters/`)

| File | Kích thước ảnh | Kích thước frame | Bố cục (cột × hàng) | Thứ tự hàng (hướng) | Frame đứng / đi | Tỉ lệ vẽ đề nghị |
|------|----------------|------------------|----------------------|---------------------|------------------|------------------|
| `pirate_male.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |
| `pirate_female.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |

- `Gender::Male` → `pirate_male.png` (thuyền trưởng mũ đầu lâu)
- `Gender::Female` → `pirate_female.png` (hải tặc khăn đỏ)

## 2. Quái thường (`assets/enemies/`)

Client chọn loại quái theo `enemy.id % N` (hiện có **8** loại):

| File | Kích thước ảnh | Kích thước frame | Bố cục (cột × hàng) | Thứ tự hàng (hướng) | Frame đứng / đi | Tỉ lệ vẽ đề nghị |
|------|----------------|------------------|----------------------|---------------------|------------------|------------------|
| `enemy_slime.png` | `64x64` | `16x16` | `4 × 4` | `0: Down`, `1: Left`, `2: Right`, `3: Up` | Đứng: cột `0`; Đi: `[0, 1, 2, 3]` | `2x` (`32x32`) |
| `enemy_spider.png` | `64x64` | `16x16` | `4 × 4` | `0: Down`, `1: Left`, `2: Right`, `3: Up` | Đứng: cột `0`; Đi: `[0, 1, 2, 3]` | `2x` (`32x32`) |
| `enemy_cultist.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |
| `enemy_fire_spirit.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |
| `enemy_water_spirit.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |
| `enemy_wind_spirit.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |
| `enemy_earth_spirit.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |
| `enemy_dark_spirit.png` | `48x72` | `16x18` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `2x` (`32x36`) |

## 3. Boss (`assets/bosses/`)

Mỗi file là 1 frame đơn nền trong suốt, nổi bật hơn quái thường (vẽ `1x` hoặc `1.25x`, có thể lật ngang theo hướng di chuyển):

| File | Kích thước | Gợi ý gắn với `boss: Option<Fruit>` / stage |
|------|------------|---------------------------------------------|
| `boss_deep_thunder.png` | `93x97` | Boss chính giữ `Fruit::DeepThunder` (Sấm Ngầm — quái biển bóng đêm xanh điện) |
| `boss_ember.png` | `93x97` | Boss giữ `Fruit::Ember` hoặc biến thể map dung nham |
| `boss_shadow.png` | `93x97` | Boss bóng tối / biến thể stage cao |
| `boss_pirate_raider.png` | `48x63` | Boss thuyền trưởng hải tặc (tay móc, chân gỗ, kiếm) |
| `boss_skeleton_captain.png` | `44x69` | Boss xương hải tặc (kiếm vàng, khiên đầu lâu) |

## 4. Rương & Tàu (`assets/props/`)

| File | Kích thước gốc | Tỉ lệ vẽ đề nghị | Ghi chú bố trí |
|------|----------------|------------------|----------------|
| `pirate_ship.png` | `180x80` | `2x` (`360x160`) | Hình trang trí đi lên được; đặt tâm ngang `x = 800`, tâm dọc quanh `y = 520` để 3 rương tại `(680, 500)`, `(800, 500)`, `(920, 500)` nằm gọn trên mặt boong gỗ. |
| `chest_closed.png` | `16x16` | `2x` (`32x32`) | Rương chưa mở trên boong tàu. |
| `chest_open.png` | `16x16` | `2x` (`32x32`) | Rương đã mở (nếu client muốn hiện hiệu ứng mở nhanh trước khi biến mất). |
| `gold_pile.png` | `16x16` | `2x` (`32x32`) | Vật phẩm trang trí kho báu tùy chọn. |

## 5. Trái năng lực & trái thường (`assets/fruits/`)

Tất cả đều `16x16` (1 frame, nền trong suốt, vẽ `2x` = `32x32` trên HUD hoặc trên sân), phân biệt bằng cả **màu sắc** và **hình dáng**:

| File | Enum / ý nghĩa | Nhận diện thị giác |
|------|----------------|--------------------|
| `whirlwind.png` | `Fruit::Whirlwind` (Lốc Xoáy) | Tròn, xanh lá có sọc gió |
| `boulder.png` | `Fruit::Boulder` (Đá Tảng) | Bầu dục thô, nâu đất cứng |
| `ember.png` | `Fruit::Ember` (Than Hồng) | Dài cong sắc nét, đỏ rực |
| `deep_thunder.png` | `Fruit::DeepThunder` (Sấm Ngầm — hiếm) | Chùm tam giác, tím thẫm |
| `plain.png` | `plain_fruit` (trái thường) | Tròn có lá xanh, cam tươi |

## 6. Nền 3 map (`assets/maps/`)

Cả 3 file dùng **cùng một bố cục lưới `160x144` (`10 × 9` ô `16x16`, vẽ `2x` = `32x32` / ô)** nên client chỉ cần một hàm vẽ tilemap duy nhất và đổi texture theo `(stage - 1) % 3`:

| Stage | File | Bối cảnh |
|-------|------|----------|
| `1` (hoặc `stage % 3 == 1`) | `map1_tropical_tileset.png` | Vịnh Đảo Cát — biển xanh ngọc, bãi cát vàng, cỏ đảo |
| `2` (hoặc `stage % 3 == 2`) | `map2_storm_cove_tileset.png` | Bến Đá Biển Bão — biển xanh thẫm, bờ đá ướt, rêu ven biển |
| `3` (hoặc `stage % 3 == 0`) | `map3_volcanic_tileset.png` | Đảo Dung Nham — biển dung nham đỏ cam, tro núi lửa, đá bazan |

### Chỉ số ô cơ bản (giống hệt nhau ở cả 3 tileset, tính theo `(col, row)` 0-indexed, mỗi ô `16x16`):
- **Nước / Dung nham nguyên khối:** `(0, 0)` (hoặc `(0, 1)`, `(0, 3)`)
- **Đất/Cỏ/Đá trung tâm nguyên khối:** `(1, 0)` (vùng đảo trong)
- **Cát/Bờ đá/Tro nguyên khối:** `(2, 0)` (hoặc `(2, 3)`)
- **Cụm viền đảo Cỏ–Nước 3×3:** `col = 3..5, row = 0..2`
- **Cụm viền bãi Cát–Nước 3×3:** `col = 3..5, row = 3..5`
- **Cụm đảo nhỏ Cỏ–Cát 3×3:** `col = 0..2, row = 6..8`
