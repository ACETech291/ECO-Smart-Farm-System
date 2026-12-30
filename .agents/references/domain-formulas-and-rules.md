# Quy tắc Nghiệp vụ & Công thức Miền — ECO Smart Farm System

> Chuyển giao chuẩn hóa nghiệp vụ từ dự án tiền nhiệm sang kiến trúc 100% Rust (`rust_decimal::Decimal`, `RoundingStrategy::MidpointAwayFromZero` = `HALF_UP`, PostgreSQL 16 + SQLx).

---

## 1. Quản lý Lô Tồn kho FIFO & Giá Bình quân Gia quyền

### 1.1. Mô hình Dữ liệu trên `inventory_items`
- **Không dùng bảng `inventory_batches` riêng** và **loại bỏ hoàn toàn** `expiry_date`, `lot_number`, `min_stock`.
- Không đặt ràng buộc `UNIQUE(warehouse_id, product_id)`. Bảng `inventory_items` lưu **mỗi đợt nhập là 1 dòng** với các cột cốt lõi:
  - `purchase_invoice_item_id` (`UNIQUE`, nullable): gắn trực tiếp tới dòng hàng trong `purchase_invoice_items`.
  - `price`: `NUMERIC(19, 2)` (đơn giá riêng của từng đợt nhập).
  - `stock`: `NUMERIC(19, 6)` (số lượng tồn khả dụng hiện tại).
  - `deleted`: `BOOLEAN NOT NULL DEFAULT FALSE`.
  - `created_at`: `TIMESTAMPTZ` dùng cho thứ tự xuất FIFO (`ORDER BY created_at ASC, id ASC`).
- **Mã lô hiển thị (UI & Trợ lý AI):** `#<yyyyMMdd-HHmm>` theo `created_at` múi giờ `Asia/Ho_Chi_Minh` (UTC+7), ví dụ `Cám Higro 01 #20261117-0830`.
- **Kho nhận hóa đơn:** Mỗi dòng ghi `purchase_invoice_items.warehouse_id`: ưu tiên kho chỉ định; nếu chưa chọn thì dùng Kho tổng cấu hình (`is_general = TRUE AND deleted = FALSE`). Form OCR hoặc bước xác nhận chọn kho hiện có qua `{items: [{itemId, warehouseId}]}`; backend **không** đoán theo tên, **không** lấy kho đầu tiên và **không** tự tạo kho. Nháp được phép chưa có kho; đổi Kho tổng không di chuyển dữ liệu đã nhập.
- **Quy tắc ghi kho:**
  - **Nhập hóa đơn:** Dòng danh mục thủ công chưa từng nhập (`purchase_invoice_item_id IS NULL AND stock = 0 AND deleted = FALSE`) được tận dụng cho đợt nhập đầu tiên; mọi đợt nhập tiếp theo **luôn tạo dòng `inventory_items` mới** (kể cả khi trùng đơn giá).
  - **Tạo/sửa danh mục thủ công:** Kiểm tra chống trùng `(warehouse_id, product_id)` trên các dòng `deleted = FALSE` (`INVENTORY_DUPLICATE`). Lô đã xóa mềm không ngăn tạo lại hàng.

### 1.2. Giá Bình quân Gia quyền (`Weighted Average Cost`) & FIFO
- **Giá Bình quân Gia quyền** (chỉ tính trên các lô còn tồn `stock > 0 AND deleted = FALSE` theo nhóm kho/sản phẩm/đơn vị):
  $$\text{Weighted Avg Price} = \operatorname{ROUND}\!\left(\frac{\sum_{i} \left(\text{stock}_i \times \text{price}_i\right)}{\sum_{i} \text{stock}_i},\ 0,\ \texttt{HALF\_UP}\right) \quad (\text{nếu } \sum \text{stock}_i > 0,\ \text{ngược lại } 0)$$
- Lô hết tồn (`stock = 0`) không góp vào bình quân. Xóa lô hết tồn đặt `deleted = TRUE`, giữ nguyên ID/FK/FIFO; hoàn kho qua `return_stock` tự đặt `deleted = FALSE` để hiện lại.
- **Trừ kho FIFO & Hoàn tác 1:1:**
  1. Trong PostgreSQL transaction, khóa các lô cùng `(warehouse_id, product_id, unit_id)` với `deleted = FALSE AND stock > 0`, sắp xếp `ORDER BY created_at ASC, id ASC FOR UPDATE`.
  2. Trừ từng lô bằng câu lệnh nguyên tử `UPDATE inventory_items SET stock = stock - $2 WHERE id = $1 AND stock >= $2`. Nếu ảnh hưởng `0` dòng $\rightarrow$ trả `STOCK_NOT_ENOUGH` (`MSG27`) hoặc `STOCK_CHANGED`.
  3. Lưu từng phần phân bổ vào bảng allocations (`inventory_item_id`, `quantity`), tính tổng chi phí theo giá gốc từng lô:
     $$\text{Cost} = \operatorname{ROUND}\!\left(\sum_{i} \left(\text{take}_i \times \text{price}_i\right),\ 0,\ \texttt{HALF\_UP}\right)$$
  4. Khi hoàn tác (`undo`), hoàn trả đúng từng dòng phân bổ (`stock = stock + qty, deleted = FALSE`).
- **Xóa kho (chỉ `OWNER`, nguyên tử & idempotent):** Chuyển nguyên các dòng `inventory_items` sang Kho tổng (không gộp lô, không đổi giá/tồn/ID). Chuyển liên kết khu nuôi (`farm_area_warehouses`), đánh dấu `warehouses.deleted = TRUE`; chứng từ giữ FK cũ và `undo` trả đúng ID lô ở kho nhận. Xóa chính Kho tổng bắt buộc chỉ định kho thay thế; gọi lặp lại không chuyển tiếp lần nữa.

---

## 2. Liên kết `Khu nuôi -> Kho hàng` & `Khu/Chuồng -> Công nhân`

```mermaid
flowchart LR
    Area["Khu nuôi (farm_areas)"] -->|"farm_area_warehouses (N-N)"| Wh["Kho cám (FEED) & Kho thuốc (MEDICINE)"]
    Area -->|"1-N"| Barn["Chuồng nuôi (barns)"]
    Area -->|"farm_area_workers (N-N)"| Worker["Công nhân phụ trách"]
    Barn -.->|"workers_override = FALSE/NULL\nKế thừa từ Khu nuôi"| Worker
    Barn -->|"workers_override = TRUE\nDanh sách riêng (barn_workers)"| Worker
    Worker -.->|"Tự động giải quyết kho của Khu"| Wh
```

1. **Liên kết Kho theo Khu nuôi:**
   - Khi tạo/sửa `farm_areas`, chủ trại có thể chọn sẵn các kho (`warehouse_ids`) vào `farm_area_warehouses` (hỗ trợ nhiều khu **dùng chung kho**).
   - Nếu không chọn kho có sẵn, hệ thống tự tạo cặp kho riêng theo tên khu: **`Kho cám <Tên khu>`** (`kind = 'FEED'`) và **`Kho thuốc <Tên khu>`** (`kind = 'MEDICINE'`).
   - Đổi tên khu: chỉ tự đổi tên kho nếu kho đó không dùng chung với khu khác.
   - Xóa khu: gỡ liên kết trong `farm_area_warehouses`; kho trống & không dùng chung thì xóa, kho đã có tồn/sản phẩm/phiếu hoặc đang dùng chung thì giữ lại.
2. **Kế thừa Công nhân & Giải quyết Kho Xuất:**
   - Chuồng có `workers_override = FALSE` (hoặc `NULL`) tự động kế thừa công nhân của Khu (`farm_area_workers`); bật `workers_override = TRUE` mới đọc từ `barn_workers`.
   - Công nhân phụ trách Khu/Chuồng **tự động được phép** xác nhận việc và trừ kho cám/thuốc thuộc Khu đó (đối chiếu tên sản phẩm chuẩn hóa NFC + `UsageUnit`), không cần gán thủ công công nhân vào từng kho.

---

## 3. Công thức KPI Sinh học, Giá thành & Backtest Lứa nuôi

### 3.1. Công thức Cốt lõi (100% `Decimal` + `HALF_UP`)
- **Sinh khối hiện có:**
  $$\text{Biomass (kg)} = \operatorname{ROUND}\!\left(\text{AvgWeightKg} \times \text{CurrentLiveQty},\ 1,\ \texttt{HALF\_UP}\right)$$
- **Tăng trọng thuần:**
  $$\text{Gain (kg)} = \text{RawBiomass} + \text{OutWeightKg} - \text{ImportWeightKg} - \text{TransferInWeightKg} + \text{CarriedGainKg}$$
  *(Trong đó $\text{OutWeightKg} = \text{HarvestedWeightKg} + \text{CullWeightKg} + \text{TransferOutWeightKg}$).*
- **Hệ số Chuyển đổi Thức ăn (`FCR`):**
  $$\text{FCR} = \operatorname{ROUND}\!\left(\frac{\text{FeedConsumedKg}}{\text{Gain}},\ 2,\ \texttt{HALF\_UP}\right) \quad (\text{null nếu } \text{Gain} \le 0 \text{ hoặc } \text{FeedConsumedKg} \le 0)$$
- **Tăng trọng bình quân ngày (`ADG`, g/con/ngày):**
  $$\text{ADG} = \operatorname{ROUND}\!\left(\frac{\max\!\left(0,\ \text{AvgWeightKg} - \text{InitialAvgWeightKg}\right) \times 1000}{\text{AgeDays}},\ 1,\ \texttt{HALF\_UP}\right)$$
- **Tỷ lệ Hao hụt & Tỷ lệ Sống (`%`):**
  $$\text{LossRate} = \operatorname{ROUND}\!\left(\frac{(\text{Deaths} + \text{Culls}) \times 100}{\text{SurvivalBase}},\ 2,\ \texttt{HALF\_UP}\right), \qquad \text{SurvivalRate} = \frac{(\text{SurvivalBase} - \text{Loss}) \times 100}{\text{SurvivalBase}}$$
- **Tổng Chi phí Lứa & Giá vốn/kg:**
  $$\text{TotalCost} = \text{ChickCost} + \text{FeedCost} + \text{MedicineCost} + \text{OtherDirectCost}$$
  *(Bỏ qua `ELECTRICITY`, `WATER`, `LABOR` vì không tính vào chi phí trực tiếp lứa).*
  $$\text{CostPerKg} = \operatorname{ROUND}\!\left(\frac{\text{TotalCost}}{\text{BiomassKg} + \text{HarvestedWeightKg}},\ 0,\ \texttt{HALF\_UP}\right)$$

### 3.2. Định mức Chuẩn, Ngưỡng Sai lệch & Quy tắc Đàn
- **Bảng mẫu tiêu chuẩn (`MT001` – `MT004`):**

| Giai đoạn ngày tuổi | Giống tham chiếu | Trọng lượng mục tiêu | Tiêu thụ / con / ngày | FCR chuẩn |
| :--- | :--- | :--- | :--- | :--- |
| **Úm (1 – 21 ngày)** | `Gà Mía thương phẩm` (`MT001`) | `0.45 kg` | `35 g` | `1.25` |
| **Sinh trưởng (22 – 50 ngày)** | `Gà Mía thương phẩm` (`MT002`) | `1.40 kg` | `85 g` | `1.80` |
| **Vỗ béo (51 – 75 ngày)** | `Gà J-Dabaco thương phẩm` (`MT003`) | `2.35 kg` | `125 g` | `2.10` |
| **Nuôi dài ngày thả đồi (45 – 90 ngày)** | `Gà Ta Lạc Thủy thả đồi` (`MT004`) | `2.10 kg` | `110 g` | `2.35` |

- **Ngưỡng sai lệch Phiếu việc:** Cám **`±10%`**, Thuốc & Vắc-xin **`±1%`**. Vượt ngưỡng bắt buộc nhập `note` lý do (`DAILY_TASK_NOTE_REQUIRED`).
- **Tách/chuyển đàn:** Tách sang chuồng trống tự mở lứa mới giữ nguyên `hatch_date`, cộng dồn `carried_days` và chia tỷ lệ `moved / current_quantity` (`scale = 3, HALF_UP`) cho `carried_feed_kg`, `carried_feed_cost`, `carried_gain_kg` và `cycle_carried_expenses`.
- **Hạn nhập đàn cùng lứa (`MAX_IMPORT_SPREAD_DAYS = 3`):** Không được cách ngày nhập con giống đầu tiên quá 3 ngày (theo múi giờ `Asia/Ho_Chi_Minh`). Quá hạn khóa nhập thêm đàn ở cả UI và API (`FLOCK_IMPORT_CLOSED`). Đàn mua đã lưu trữ vẫn giữ mốc ngày đầu tiên.
- **Nhập đàn & sửa khai báo ban đầu:** Tối đa 1 đàn mỗi giới tính (`MALE`/`FEMALE`), `MIXED` (Xô) độc lập với Trống/Mái. Sửa/xóa khai báo ban đầu chỉ `OWNER`, khi chưa có chương trình, đàn `PURCHASE` nguyên trạng và chưa có nhật ký/chuyển/bán/bệnh án hoặc thanh toán. Hóa đơn có thanh toán không được sửa/xóa (`MSG39`).
- **Backtest Báo cáo (`[from, to]`):** Dữ liệu phát sinh lọc theo `[from, to]`; tồn đàn tại `effective_to = min(to, cycle_end_date_or_today)` tính lùi bằng `future_qty_delta` trên `flock.quantity`; tách rõ `realized_profit` (lứa `CLOSED`) với `wip_cost`/`wip_revenue` (lứa `ACTIVE`).

### 3.3. Lịch chăm sóc 90 ngày chuẩn trang trại (tham chiếu thiết kế seed/chương trình)
- **Định mức Cám 3 giai đoạn (trên 1.000 con):**
  - Ngày 1 – 30 (Cám mảnh): `30 bao / 1.000 con / 30 ngày`, **4 cữ/ngày** (sáng, trưa, chiều, tối).
  - Ngày 31 – 60 (Cám phát triển): `100 bao / 1.000 con / 30 ngày`, **3 cữ/ngày** (sáng, trưa, tối).
  - Ngày 61 – 90 (Cám vỗ béo): `130 bao / 1.000 con / 30 ngày`, **2 cữ/ngày** (sáng, tối).
- **Thuốc uống / Men tiêu hóa / Thuốc bổ:**
  - Ngày 1 – 7 (bình xách tay): Thuốc úm `0,5 gói / 1.000 con`.
  - Ngày 7 – 15: Men tiêu hóa hằng ngày (liều để `NULL` nếu chưa xác nhận).
  - Ngày 15 – 60: Men tiêu hóa + bổ thận, gan, vitamin (liều để `NULL` nếu chưa xác nhận).
  - Từ ngày 75+: Sâm kích lườn (liều để `NULL` nếu chưa xác nhận).
- **Lịch Vắc-xin & Thủ thuật (90 ngày):** Ngày 3 (3 chủng Thận/IB/Newcastle-Lasota/Viêm phế quản), Ngày 8 (Gumboro), Ngày 12 (Đậu gà), Ngày 16 (IB lần 2 + **Làm mỏ lần 1**), Ngày 21 (Nhắc Gumboro), Ngày 28 (ILT), Ngày 35 (Tiêm Cúm gia cầm), Ngày 45 (**Làm mỏ lần 2**), Ngày 70 (Nhắc Newcastle + Cúm).

---

## 4. Cám Nguyên bao, Chương trình & Bệnh án

- `FarmingProgramStep` loại `FEED` dùng đơn vị `g/con/ngày`; chế độ `BAGS_PER_1000_BIRDS` giữ `bags_per_1000_birds` và `bag_weight_kg` để round-trip định mức gốc. Số cữ chia đều làm tròn 3 chữ số thập phân.
- Daily task group key: `category + I<inventory_item_id>` (khi có item) hoặc `N<tên chuẩn hóa>`; cám thêm `:M<cữ>`.
- **Cám nguyên bao (`cycle_opened_feeds`):** Khi cám lẻ trong chuồng thiếu thì trừ nguyên bao qua FIFO và theo dõi `remaining_kg` / `remaining_value` theo `(cycle_id, product_id)`. `DailyTaskLog` lưu `opened_bags_kg/cost`, `actual/cost` và allocations; `FeedRecord` phản ánh kg thực ăn. Khi `undo` phải cân đối lại cả bao mở, phần dư và chi phí — không chỉ cộng tồn kho.
- `DRINKING_MEDICINE`, `MEDICINE`, `VACCINE`: thiếu liều/đơn vị rõ thì kế hoạch ở trạng thái `unknown`, không giả liều hay tự ghi đã dùng.
- `CARE_PROCEDURE` cho thủ thuật (làm mỏ); việc định kỳ qua `barn_routine_task_catalog` / `barn_routine_task_checks`, việc giao thêm qua `work_tasks` / `work_task_checks`.
- **Bệnh án (`cycle_diseases` / `treatment_logs`):** Có bảng allocations thuốc riêng và expense liên kết; xóa đợt điều trị (`delete_treatment`) hoàn trả đúng lô FIFO.
- **Đóng lứa (`close` workflow):** Kiểm tra ngày cuối và xử lý cám đã mở dư / bệnh án đang mở, không chỉ đổi trạng thái sang `CLOSED`.

---

## 5. Xuất bán Nhiều dòng (JSONB) & Công nợ

- Đơn xuất bán nhận `items` từ **1–100 dòng** (lưu dưới dạng JSONB `sales_orders.items`, không tách bảng riêng), `cycle_id` và tùy chọn `flock_id`; `total_weight` scale = 3; tổng con/kg/tiền tính cộng dồn từ từng dòng, `unit_price` tổng là bình quân tương thích.
- Các dòng trong cùng 1 đơn phải thuộc **cùng 1 lứa** và kiểm tra tổng tồn cộng dồn trước khi ghi.
- **Phân bổ đàn:** Không có `flock_id` thì phân bổ các đàn `ACTIVE` theo `import_date ASC, id ASC`; có `flock_id` chỉ trừ đúng đàn đó.
- **Cặp Trống/Mái (`male_quantity` / `female_quantity`):** Không âm và cộng đúng bằng `quantity`. Lứa có phân loại Trống/Mái chỉ trừ đúng `MALE`/`FEMALE`, **không mượn đàn `MIXED`**.
- Mỗi `flock_movement` lưu `sales_order_id`, giá từng dòng và trọng lượng phân bổ khớp dòng. Khi cập nhật đơn: hoàn tất cả allocations cũ rồi lập kế hoạch trừ mới trong **cùng 1 transaction**. Đối soát `customer.total_bought` / `debt` với tổng đơn & thanh toán.
- **Lỗi cũ cần tránh lặp lại khi code Rust:**
  1. Không làm mất `flock_id` cấp đơn khi `cycle_id` bị `None` ở đơn nhiều dòng (luôn suy ra `cycle_id` từ `flock_id` trước khi lập kế hoạch).
  2. Khi bán hết đàn (`current_live_qty == 0`), **không** tự đặt `CLOSED` bỏ qua `close` workflow (phải xử lý cám mở dư & bệnh án).
