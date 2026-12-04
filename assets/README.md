# Hướng dẫn quy cách sprite, tile & icon trong `assets/`

Tất cả file đều là **PNG nền trong suốt** (pixel art, khuyến nghị render `image-rendering: pixelated` / nearest-neighbor).
Toàn bộ giấy phép (CC0 1.0 và CC-BY 3.0) ghi chi tiết từng file trong `assets/CREDITS.md`.
Người chơi có thể thả ảnh tự vẽ vào `assets/custom/<thư-mục>/<tên-file>.png` để ghi đè ảnh mặc định mà không cần sửa code.

## 1. Nhân vật người chơi (`assets/characters/`)

Độ phân giải cao (`32x36` / frame, viền đậm + bóng tròn mềm dưới chân), giữ nguyên bố cục `3 × 4` để client tự suy cỡ frame từ `natural_width / 3`, `natural_height / 4`:

| File | Kích thước ảnh | Kích thước frame | Bố cục (cột × hàng) | Thứ tự hàng (hướng) | Frame đứng / đi | Cỡ đích (map px) |
|------|----------------|------------------|----------------------|---------------------|------------------|------------------|
| `pirate_male.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |
| `pirate_female.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |

- `Gender::Male` → `pirate_male.png` (thuyền trưởng mũ tam giác đầu lâu, áo choàng đỏ)
- `Gender::Female` → `pirate_female.png` (hải tặc khăn đỏ, áo trắng + ghi-lê xanh biển)

## 2. Quái thường (`assets/enemies/`)

Client chọn loại quái theo `enemy.id % N` (hiện có **8** loại, tất cả đã nâng lên độ phân giải gấp đôi, viền đậm + bóng tròn dưới chân, hình dáng riêng biệt):

| File | Kích thước ảnh | Kích thước frame | Bố cục (cột × hàng) | Thứ tự hàng (hướng) | Frame đứng / đi | Cỡ đích (map px) |
|------|----------------|------------------|----------------------|---------------------|------------------|------------------|
| `enemy_slime.png` | `128x128` | `32x32` | `4 × 4` | `0: Down`, `1: Left`, `2: Right`, `3: Up` | Đứng: cột `0`; Đi: `[0, 1, 2, 3]` | `48x48` |
| `enemy_spider.png` | `128x128` | `32x32` | `4 × 4` | `0: Down`, `1: Left`, `2: Right`, `3: Up` | Đứng: cột `0`; Đi: `[0, 1, 2, 3]` | `48x48` |
| `enemy_cultist.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |
| `enemy_fire_spirit.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |
| `enemy_water_spirit.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |
| `enemy_wind_spirit.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |
| `enemy_earth_spirit.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |
| `enemy_dark_spirit.png` | `96x144` | `32x36` | `3 × 4` | `0: Up`, `1: Right`, `2: Down`, `3: Left` | Đứng: cột `1`; Đi: `[0, 1, 2, 1]` | `48x54` |

## 3. Boss (`assets/bosses/`)

Mỗi file là 1 frame đơn nền trong suốt (tác phẩm gốc của Antifarea CC-BY 3.0 đã bổ sung viền đậm 1px và bóng tròn mềm dưới chân):

| File | Kích thước | Gợi ý gắn với `boss: Option<Fruit>` / stage |
|------|------------|---------------------------------------------|
| `boss_deep_thunder.png` | `97x103` | Boss chính giữ `Fruit::DeepThunder` (Sấm Ngầm) |
| `boss_ember.png` | `97x103` | Boss giữ `Fruit::Ember` (Than Hồng) |
| `boss_shadow.png` | `97x103` | Boss bóng tối / biến thể stage cao |
| `boss_pirate_raider.png` | `52x69` | Boss giữ `Fruit::Whirlwind` (Thuyền trưởng hải tặc tay móc, chân gỗ) |
| `boss_skeleton_captain.png` | `48x75` | Boss giữ `Fruit::Boulder` (Đô đốc xương kiếm vàng, khiên đầu lâu) |

## 4. Tàu, Rương & Vật trang trí 3 map (`assets/props/`)

### 4a. Tàu & Rương
| File | Kích thước gốc | Cỡ vẽ đề nghị | Ghi chú bố trí |
|------|----------------|---------------|----------------|
| `pirate_ship.png` | `180x80` | `360x160` | Hình trang trí đi lên được; tâm ngang `x = 800`, 3 rương tại `(680/800/920, 500)`. |
| `chest_closed.png` | `16x16` | `32x32` | Rương chưa mở trên boong tàu. |
| `chest_open.png` | `16x16` | `32x32` | Rương đã mở. |
| `gold_pile.png` | `16x16` | `32x32` | Kho báu trang trí tùy chọn. |

### 4b. Vật trang trí theo 3 chủ đề map (`tropical` / `storm` / `volcanic`)
Tất cả đều có viền đậm; cây, bụi và đá có sẵn bóng tròn mềm dưới chân. Thay `<theme>` bằng `tropical` (stage 1), `storm` (stage 2), hoặc `volcanic` (stage 3):

| File | Kích thước gốc | Cỡ vẽ đề nghị | Vai trò trang trí |
|------|----------------|---------------|-------------------|
| `tree_<theme>.png` | `48x64` | `56x74` – `64x84` | Cây tán tròn xếp cụm làm viền rừng / góc đảo (neo chân gốc cây để chồng lớp Y đẹp). |
| `bush_<theme>.png` | `32x32` | `32x32` – `40x40` | Bụi cây tròn rải quanh rừng cây và lối đi. |
| `tall_grass_<theme>.png` | `32x32` | `28x28` – `36x36` | Cụm cỏ cao rải ngẫu nhiên trên thảm cỏ. |
| `rock_<theme>.png` | `32x32` | `32x32` – `40x40` | Đá rêu / đá ướt / đá bazan nứt dung nham. |
| `flower_<theme>.png` | `32x32` | `24x24` – `32x32` | Khóm hoa lấp lánh tạo điểm nhấn trên nền cỏ/đất. |

## 5. Trái năng lực & trái thường (`assets/fruits/`)

Tất cả đều `16x16` (1 frame, nền trong suốt, vẽ `32x32` trên HUD hoặc trên sân):

| File | Enum / ý nghĩa | Nhận diện thị giác |
|------|----------------|--------------------|
| `whirlwind.png` | `Fruit::Whirlwind` (Lốc Xoáy — Biến hình, Thường) | Tròn, xanh lá có sọc gió |
| `boulder.png` | `Fruit::Boulder` (Đá Tảng — Siêu nhân, Thường) | Bầu dục thô, nâu đất cứng |
| `ember.png` | `Fruit::Ember` (Than Hồng — Tự nhiên, Thường) | Dài cong sắc nét, đỏ rực |
| `deep_thunder.png` | `Fruit::DeepThunder` (Sấm Ngầm — Tự nhiên, Hiếm) | Chùm tam giác, tím thẫm |
| `plain.png` | `plain_fruit` (trái thường) | Tròn có lá xanh, cam tươi |

## 6. Nền 3 map (`assets/maps/`)

Cả 3 file đã nâng lên độ phân giải **`320x288` (`10 × 9` ô `32x32`)** — giữ nguyên tuyệt đối bố cục chỉ số ô nên hàm vẽ tilemap hiện tại của client tự nhận mà không bị lệch:

| Stage | File | Bối cảnh |
|-------|------|----------|
| `1` (`stage % 3 == 1`) | `map1_tropical_tileset.png` | Vịnh Đảo Cát — cỏ xanh có đốm nhiễu, đất nâu/cát viền răng cưa, biển xanh ngọc |
| `2` (`stage % 3 == 2`) | `map2_storm_cove_tileset.png` | Bến Đá Biển Bão — rêu xanh thẫm, đá ướt viền răng cưa, biển bão xanh đậm |
| `3` (`stage % 3 == 0`) | `map3_volcanic_tileset.png` | Đảo Dung Nham — nền tro núi lửa, bờ đá bazan, biển dung nham rực lửa |

### Chỉ số ô chuẩn (0-indexed `(col, row)`, mỗi ô `32x32`):
- **Nước / Dung nham nguyên khối:** `(0, 0)` (hoặc `(0, 1)`, `(0, 3)`)
- **Cỏ xanh có đốm nhiễu / nền đảo:** `(1, 0)`
- **Đất nâu / cát nguyên khối:** `(2, 0)` (hoặc `(2, 3)`)
- **Cụm viền đảo Cỏ–Nước 3×3:** `col = 3..5, row = 0..2`
- **Cụm viền bãi Cát/Đất–Nước 3×3:** `col = 3..5, row = 3..5`
- **Cụm thảm Cỏ trên nền Đất (viền răng cưa) 3×3:** `col = 0..2, row = 6..8`
- **Cụm mảng Đất nâu trên nền Cỏ (viền răng cưa) 3×3:** `col = 3..5, row = 6..8`

## 7. Hiệu ứng chiêu thức (`assets/effects/`)

### 7a. Spritesheet nhiều frame (`128x32` = `4 × 1` hàng ngang, mỗi frame `32x32`, nền trong suốt)
Client chỉ cần chọn chỉ số frame `frame = floor(progress * 4).clamp(0, 3)` (cắt từ `x = frame * 32, y = 0, w = 32, h = 32`). Với chiêu nổ quanh người (`from == to`), vẽ căn tâm tại `shot.to` với đường kính `~2 * shot.splash`:

| File | `shot.skill` / `shot.power` | Mô tả chuyển động 4 frame |
|------|-----------------------------|---------------------------|
| `conqueror.png` | `SkillId::Conqueror` (Bá vương, `from == to`) | Vòng sóng xung kích đỏ-đen nở rộng 360° kèm tia chớp vàng đỏ |
| `sword.png` | `SkillId::Sword` (Kiếm) | Vệt chém lưỡi liềm ánh thép xanh bạc quét cung & tan tia sáng |
| `gun.png` | `SkillId::Gun` (Súng) | Tia lửa nòng → vệt đạn vàng bay → chớp nổ sao |
| `whirlwind_strike.png` | `FruitStrike` + `Whirlwind` | Lốc xoáy 3 cánh xanh ngọc xoay nhanh |
| `whirlwind_burst.png` | `FruitBurst` + `Whirlwind` (`from == to`) | Vòng bão gió xanh ngọc bung rộng 360° |
| `boulder_strike.png` | `FruitStrike` + `Boulder` | Thiên thạch đá tảng xoay kèm mảnh sỏi bay |
| `boulder_burst.png` | `FruitBurst` + `Boulder` (`from == to`) | Sóng địa chấn & mảnh đá tảng vỡ bung 360° |
| `ember_strike.png` | `FruitStrike` + `Ember` | Cầu lửa bùng cháy nhấp nháy 4 nhịp |
| `ember_burst.png` | `FruitBurst` + `Ember` (`from == to`) | Vòng nổ hỏa diễm lan rộng 360° |
| `deep_thunder_strike.png` | `FruitStrike` + `DeepThunder` | Tia sét tím–xanh điện giật sắc 4 pha |
| `deep_thunder_burst.png` | `FruitBurst` + `DeepThunder` (`from == to`) | Vòng bão sấm sét & nhánh tia điện lan rộng 360° |

### 7b. Sprite đơn cho đòn đánh cơ bản (`16x16`, 1 frame cân tâm)
- `basic.png` (`None`), `whirlwind.png`, `boulder.png`, `ember.png`, `deep_thunder.png` — giữ nguyên cho đòn đánh cơ bản (`shot.skill == None`).

## 8. Icon kỹ năng (`assets/skills/`)

Tất cả đều **`32x32` PNG nền trong suốt** (viền huy hiệu bo góc tối đậm, phân màu rõ theo nhánh để hiển thị sắc nét trên thẻ chọn 3 kỹ năng, thanh ô kỹ năng và bảng cây kỹ năng):

- **5 kỹ năng cơ bản:** `observation.png`, `armament.png`, `conqueror.png`, `sword.png`, `gun.png`
- **12 kỹ năng trái (`<fruit>_<strike|burst|body>.png`):**
  - `whirlwind_strike.png`, `whirlwind_burst.png`, `whirlwind_body.png`
  - `boulder_strike.png`, `boulder_burst.png`, `boulder_body.png`
  - `ember_strike.png`, `ember_burst.png`, `ember_body.png`
  - `deep_thunder_strike.png`, `deep_thunder_burst.png`, `deep_thunder_body.png`
