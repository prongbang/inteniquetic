# Worldwide HDD Price Tracker (Rust + Official Affiliate APIs)

ระบบดึงข้อมูลราคา HDD แบรนด์ดังข้ามหลายประเทศแบบรายวัน พร้อมแปลงสกุลเงินคำนวณ `$/TB`, เก็บประวัติราคา 30 วัน, สร้างลิงก์ Affiliate อัตโนมัติ และสร้างหน้าเว็บเปรียบเทียบ (`output/index.html`) ที่พร้อมนำไป Deploy ฟรีบน GitHub Pages / Cloudflare Pages

## วิธีรันทันที (ไม่ต้องใช้ API Key ก็ทดสอบได้)

```bash
cp .env.example .env
cargo run
```

เมื่อรันเสร็จ จะได้ไฟล์ในโฟลเดอร์ `output/`:
- `output/index.html` — หน้าเว็บเปรียบเทียบราคาพร้อมปุ่มกรองประเทศ, กรองการใช้งาน (NAS/External/Portable), กรอง CMR-only และปุ่มคลิกลิงก์ Affiliate
- `output/comparison.md` — ตารางเปรียบเทียบแบบ Markdown
- `output/daily_report.json` — ข้อมูล JSON สำหรับต่อกับ Frontend / Bot
- `output/daily_report.csv` — ไฟล์ตารางสำหรับ Excel / Google Sheets
- `data/price_history.jsonl` — ประวัติราคารายวันสำหรับจับส่วนลดจริงในรอบ 30 วัน

## การเชื่อมต่อ Official Affiliate API (ฟรี)

เปิดไฟล์ `.env` แล้วใส่คีย์ของแพลตฟอร์มที่ต้องการ (ถ้าไม่ใส่ ระบบจะข้ามแพลตฟอร์มนั้นให้อัตโนมัติ):
1. **Amazon Creators API (OAuth 2.0):** `AMAZON_CLIENT_ID`, `AMAZON_CLIENT_SECRET` และ `AMAZON_TAG_US/UK/DE/JP`
2. **Shopee Affiliate Open API (GraphQL):** `SHOPEE_APP_ID`, `SHOPEE_APP_SECRET`
3. **Lazada Affiliate API:** `LAZADA_APP_KEY`, `LAZADA_APP_SECRET`
4. **AliExpress Affiliate Open API:** `ALIEXPRESS_APP_KEY`, `ALIEXPRESS_APP_SECRET`, `ALIEXPRESS_TRACKING_ID`

## การตั้งเวลารันทุกวันฟรี (GitHub Actions)

ไฟล์ `.github/workflows/daily.yml` ถูกตั้งค่าให้รันอัตโนมัติทุกวันเวลา **08:00 น. (01:00 UTC)** เพียง push โปรเจกต์ขึ้น GitHub แล้วใส่ API Keys ใน **Repository Settings → Secrets and variables → Actions**
