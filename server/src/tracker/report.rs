use crate::tracker::models::DailyReport;
use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn write_all_reports<P: AsRef<Path>>(out_dir: P, report: &DailyReport) -> Result<()> {
    let dir = out_dir.as_ref();
    fs::create_dir_all(dir)?;

    write_json(dir.join("daily_report.json"), report)?;
    write_csv(dir.join("daily_report.csv"), report)?;
    write_markdown(dir.join("comparison.md"), report)?;
    write_html(dir.join("index.html"), report)?;

    Ok(())
}

fn write_json<P: AsRef<Path>>(path: P, report: &DailyReport) -> Result<()> {
    let json = serde_json::to_string_pretty(report)?;
    fs::write(path, json)?;
    Ok(())
}

fn write_csv<P: AsRef<Path>>(path: P, report: &DailyReport) -> Result<()> {
    let mut wtr = csv::Writer::from_path(path)?;
    wtr.write_record([
        "part_number",
        "drive_type",
        "brand",
        "model",
        "capacity_tb",
        "recording_tech",
        "speed_spec",
        "use_case",
        "warranty_years",
        "region",
        "store_name",
        "currency",
        "price_local",
        "price_usd",
        "price_per_tb_usd",
        "discount_pct",
        "deal_badge",
        "promo_label",
        "affiliate_url",
    ])?;

    for o in &report.offers {
        wtr.write_record([
            o.part_number.as_str(),
            &o.drive_type.to_string(),
            o.brand.as_str(),
            o.model.as_str(),
            &format!("{:.0}", o.capacity_tb),
            &o.recording_tech.to_string(),
            o.speed_spec.as_str(),
            &o.use_case.to_string(),
            &o.warranty_years.to_string(),
            o.region.as_str(),
            o.store_name.as_str(),
            o.currency.as_str(),
            &format!("{:.2}", o.price_local),
            &format!("{:.2}", o.price_usd),
            &format!("{:.2}", o.price_per_tb_usd),
            &o.discount_pct
                .map(|d| format!("{:.1}", d))
                .unwrap_or_default(),
            o.deal_badge.as_deref().unwrap_or(""),
            o.promo_label.as_deref().unwrap_or(""),
            o.affiliate_url.as_str(),
        ])?;
    }
    wtr.flush()?;
    Ok(())
}

fn format_local_price(currency: &str, amount: f64) -> String {
    match currency {
        "USD" => format!("${:.2}", amount),
        "THB" => format!("฿{:.0}", amount),
        "GBP" => format!("£{:.2}", amount),
        "EUR" => format!("€{:.2}", amount),
        "JPY" => format!("¥{:.0}", amount),
        _ => format!("{:.2} {}", amount, currency),
    }
}

fn write_markdown<P: AsRef<Path>>(path: P, report: &DailyReport) -> Result<()> {
    let mut md = String::new();
    md.push_str("# Worldwide HDD & NVMe SSD Daily Price Comparison\n\n");
    md.push_str(&format!(
        "- **Updated:** `{}`\n- **FX Source:** `{}`\n- **Total Offers:** `{}`\n\n",
        report.generated_at.format("%Y-%m-%d %H:%M UTC"),
        report.fx_source,
        report.total_offers
    ));
    md.push_str("> *Disclosure: Outbound store links may contain affiliate tracking parameters at no extra cost to you.*\n\n");
    md.push_str("| $/TB | Type | Model (Part #) | Cap | Tech | Speed | Region / Store | Price | Deal / Promo | Buy Link |\n");
    md.push_str("| :---: | :---: | :--- | :---: | :---: | :---: | :--- | :---: | :--- | :---: |\n");

    for o in &report.offers {
        let local = format_local_price(&o.currency, o.price_local);
        let badge = o
            .deal_badge
            .as_deref()
            .or(o.promo_label.as_deref())
            .unwrap_or("-");
        md.push_str(&format!(
            "| **${:.2}/TB** | `{}` | **{} {}** (`{}`) | {:.0}TB | `{}` | {} | {} {} | {} (${:.0}) | {} | [Check Deal →]({}) |\n",
            o.price_per_tb_usd,
            o.drive_type,
            o.brand,
            o.model,
            o.part_number,
            o.capacity_tb,
            o.recording_tech,
            o.speed_spec,
            o.region.flag(),
            o.store_name,
            local,
            o.price_usd,
            badge,
            o.affiliate_url
        ));
    }

    fs::write(path, md)?;
    Ok(())
}

fn write_html<P: AsRef<Path>>(path: P, report: &DailyReport) -> Result<()> {
    let embedded_json = serde_json::to_string(report)?;
    let updated_str = report.generated_at.format("%Y-%m-%d %H:%M UTC").to_string();

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Worldwide Storage Deals — HDD &amp; NVMe SSD Price per TB Tracker</title>
  <style>
    :root {{
      --bg: #0b1120;
      --surface: #111827;
      --card: #161f33;
      --border: #243047;
      --text: #f1f5f9;
      --muted: #94a3b8;
      --accent: #38bdf8;
      --purple: #a78bfa;
      --cta: #10b981;
      --cta-hover: #059669;
      --hot: #f97316;
      --cmr: #22c55e;
      --smr: #f59e0b;
    }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, "Noto Sans Thai", sans-serif;
      background: var(--bg);
      color: var(--text);
      line-height: 1.5;
    }}
    .container {{ max-width: 1180px; margin: 0 auto; padding: 24px 16px 64px; }}
    header {{
      display: flex; flex-wrap: wrap; justify-content: space-between; align-items: flex-start;
      gap: 16px; margin-bottom: 20px; border-bottom: 1px solid var(--border); padding-bottom: 18px;
    }}
    h1 {{ margin: 0; font-size: 1.7rem; letter-spacing: -0.02em; }}
    .subtitle {{ color: var(--muted); margin: 6px 0 0; font-size: 0.94rem; }}
    .header-right {{ display: flex; flex-direction: column; align-items: flex-end; gap: 8px; }}
    .lang-switch {{ display: inline-flex; background: var(--surface); border: 1px solid var(--border); border-radius: 999px; padding: 3px; }}
    .lang-btn {{
      border: none; background: transparent; color: var(--muted); padding: 5px 12px;
      border-radius: 999px; font-size: 0.82rem; font-weight: 700; cursor: pointer; transition: 0.15s;
    }}
    .lang-btn.active {{ background: var(--accent); color: #0b1120; }}
    .meta {{ color: var(--muted); font-size: 0.82rem; text-align: right; }}
    .geo-banner {{
      display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px;
      background: rgba(56, 189, 248, 0.08); border: 1px solid rgba(56, 189, 248, 0.3);
      border-radius: 10px; padding: 9px 14px; margin-bottom: 18px; font-size: 0.86rem;
    }}
    .geo-banner button {{
      background: transparent; color: var(--accent); border: 1px solid rgba(56, 189, 248, 0.45);
      border-radius: 999px; padding: 4px 11px; font-size: 0.8rem; font-weight: 600; cursor: pointer;
    }}
    .geo-banner button:hover {{ background: rgba(56, 189, 248, 0.15); }}

    /* Top 3 Spotlight Cards */
    .top3-section {{ margin-bottom: 22px; }}
    .top3-title {{ font-size: 1.05rem; font-weight: 800; margin: 0 0 10px; display: flex; align-items: center; gap: 8px; }}
    .top3-grid {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; }}
    .top-card {{
      background: linear-gradient(160deg, #1b2640 0%, #131c30 100%);
      border: 1px solid var(--border); border-radius: 14px; padding: 15px 16px;
      display: flex; flex-direction: column; justify-content: space-between; gap: 10px;
      position: relative; overflow: hidden;
    }}
    .top-card.gold {{ border-color: rgba(56, 189, 248, 0.55); }}
    .top-card.fire {{ border-color: rgba(249, 115, 22, 0.55); }}
    .top-card.pro {{ border-color: rgba(167, 139, 250, 0.55); }}
    .top-tag {{ font-size: 0.75rem; font-weight: 800; text-transform: uppercase; letter-spacing: 0.04em; }}
    .top-card.gold .top-tag {{ color: var(--accent); }}
    .top-card.fire .top-tag {{ color: #fb923c; }}
    .top-card.pro .top-tag {{ color: var(--purple); }}
    .top-card h4 {{ margin: 4px 0 2px; font-size: 1rem; }}
    .top-metric {{ display: flex; align-items: baseline; justify-content: space-between; margin-top: 4px; }}
    .top-price {{ font-size: 1.3rem; font-weight: 800; }}
    .top-pertb {{ font-size: 0.85rem; color: var(--accent); font-weight: 700; }}

    .controls {{
      background: var(--surface); border: 1px solid var(--border); border-radius: 14px;
      padding: 15px; display: flex; flex-direction: column; gap: 11px; margin-bottom: 18px;
    }}
    .filter-row {{ display: flex; flex-wrap: wrap; gap: 7px; align-items: center; }}
    .filter-label {{ color: var(--muted); font-size: 0.78rem; font-weight: 700; margin-right: 4px; text-transform: uppercase; min-width: 72px; }}
    .pill {{
      background: var(--card); color: var(--text); border: 1px solid var(--border);
      padding: 6px 12px; border-radius: 999px; cursor: pointer; font-size: 0.84rem; transition: 0.15s;
    }}
    .pill:hover {{ border-color: var(--accent); }}
    .pill.active {{ background: var(--accent); color: #0b1120; border-color: var(--accent); font-weight: 700; }}
    .toolbar {{
      display: flex; flex-wrap: wrap; gap: 10px; align-items: center; justify-content: space-between;
    }}
    input[type="search"], select {{
      background: var(--card); color: var(--text); border: 1px solid var(--border);
      border-radius: 8px; padding: 8px 12px; font-size: 0.88rem;
    }}
    input[type="search"] {{ flex: 1; min-width: 220px; }}
    .toggle {{ display: flex; align-items: center; gap: 6px; font-size: 0.86rem; cursor: pointer; color: var(--text); }}
    .stats-bar {{ display: flex; gap: 16px; flex-wrap: wrap; margin-bottom: 12px; color: var(--muted); font-size: 0.86rem; }}
    .stats-bar strong {{ color: var(--text); }}
    .grid {{ display: flex; flex-direction: column; gap: 11px; }}
    .offer-card {{
      background: var(--card); border: 1px solid var(--border); border-radius: 14px;
      padding: 15px 18px; display: grid;
      grid-template-columns: 115px 1fr 165px 180px;
      gap: 16px; align-items: center; transition: border-color 0.15s, transform 0.15s;
    }}
    .offer-card:hover {{ border-color: var(--accent); transform: translateY(-1px); }}
    .per-tb {{
      background: rgba(56, 189, 248, 0.12); border: 1px solid rgba(56, 189, 248, 0.35);
      border-radius: 10px; padding: 10px 8px; text-align: center;
    }}
    .per-tb.nvme {{
      background: rgba(167, 139, 250, 0.12); border-color: rgba(167, 139, 250, 0.4);
    }}
    .per-tb .val {{ font-size: 1.22rem; font-weight: 800; color: var(--accent); display: block; }}
    .per-tb.nvme .val {{ color: var(--purple); }}
    .per-tb .unit {{ font-size: 0.7rem; color: var(--muted); text-transform: uppercase; }}
    .info h3 {{ margin: 0 0 4px; font-size: 1.03rem; }}
    .part {{ color: var(--muted); font-family: ui-monospace, monospace; font-size: 0.78rem; margin-left: 6px; }}
    .badges {{ display: flex; flex-wrap: wrap; gap: 6px; margin: 6px 0; }}
    .badge {{
      font-size: 0.73rem; font-weight: 600; padding: 2px 8px; border-radius: 6px;
      background: #1e293b; color: var(--text); border: 1px solid var(--border);
    }}
    .badge.cmr {{ background: rgba(34, 197, 94, 0.14); color: #4ade80; border-color: rgba(34, 197, 94, 0.35); }}
    .badge.smr {{ background: rgba(245, 158, 11, 0.14); color: #fbbf24; border-color: rgba(245, 158, 11, 0.35); }}
    .badge.nvme {{ background: rgba(167, 139, 250, 0.16); color: #c4b5fd; border-color: rgba(167, 139, 250, 0.4); }}
    .badge.hot {{ background: rgba(249, 115, 22, 0.18); color: #fb923c; border-color: rgba(249, 115, 22, 0.45); }}
    .highlight {{ color: var(--muted); font-size: 0.83rem; margin: 2px 0 0; }}
    .price-box {{ text-align: right; }}
    .local-price {{ font-size: 1.22rem; font-weight: 800; }}
    .usd-price {{ font-size: 0.8rem; color: var(--muted); }}
    .strike {{ text-decoration: line-through; color: var(--muted); font-size: 0.8rem; margin-right: 6px; }}
    .discount {{ color: #4ade80; font-weight: 700; font-size: 0.82rem; }}
    .cta-btn {{
      display: inline-block; width: 100%; text-align: center; text-decoration: none;
      background: var(--cta); color: #052e16; font-weight: 800; font-size: 0.88rem;
      padding: 10px 14px; border-radius: 10px; transition: background 0.15s;
    }}
    .cta-btn:hover {{ background: var(--cta-hover); color: #ffffff; }}
    .store-sub {{ text-align: center; font-size: 0.77rem; color: var(--muted); margin-top: 5px; }}
    footer {{ margin-top: 32px; color: var(--muted); font-size: 0.78rem; text-align: center; }}
    @media (max-width: 900px) {{
      .top3-grid {{ grid-template-columns: 1fr; }}
      .offer-card {{ grid-template-columns: 1fr; text-align: left; }}
      .price-box {{ text-align: left; }}
      .header-right, .meta {{ align-items: flex-start; text-align: left; }}
    }}
  </style>
</head>
<body>
  <div class="container">
    <header>
      <div>
        <h1 id="t-title">💾 Worldwide Storage Deals Tracker</h1>
        <p class="subtitle" id="t-subtitle">Compare live $/TB across HDD (4TB–24TB) &amp; NVMe SSD in US, TH, UK, DE &amp; JP.</p>
      </div>
      <div class="header-right">
        <div class="lang-switch">
          <button class="lang-btn" data-lang="th">🇹🇭 ไทย</button>
          <button class="lang-btn" data-lang="en">🌐 EN</button>
        </div>
        <div class="meta">
          <div><span id="t-updated">Updated</span>: <strong>{updated}</strong></div>
          <div id="fx-info"></div>
        </div>
      </div>
    </header>

    <div class="geo-banner" id="geo-banner">
      <span id="geo-text"></span>
      <button id="geo-reset"></button>
    </div>

    <section class="top3-section" id="top3-section">
      <div class="top3-title" id="t-top3-title">🏆 Top 3 Best Value Today</div>
      <div class="top3-grid" id="top3-grid"></div>
    </section>

    <section class="controls">
      <div class="filter-row" id="type-filters">
        <span class="filter-label" id="t-type-label">Storage:</span>
        <button class="pill active" data-type="ALL" id="t-type-all">All Storage</button>
        <button class="pill" data-type="Hdd">💿 HDD (4TB–24TB)</button>
        <button class="pill" data-type="NvmeSsd">⚡ NVMe SSD (PCIe 4.0)</button>
      </div>
      <div class="filter-row" id="region-filters">
        <span class="filter-label" id="t-region-label">Region:</span>
        <button class="pill active" data-region="ALL" id="t-reg-all">🌍 All</button>
        <button class="pill" data-region="US">🇺🇸 US</button>
        <button class="pill" data-region="TH">🇹🇭 Thailand</button>
        <button class="pill" data-region="UK">🇬🇧 UK</button>
        <button class="pill" data-region="DE">🇩🇪 Germany</button>
        <button class="pill" data-region="JP">🇯🇵 Japan</button>
      </div>
      <div class="filter-row" id="usecase-filters">
        <span class="filter-label" id="t-usecase-label">Use Case:</span>
        <button class="pill active" data-usecase="ALL" id="t-uc-all">All</button>
        <button class="pill" data-usecase="Nas">🖥️ NAS / RAID</button>
        <button class="pill" data-usecase="Enterprise">🏢 Enterprise</button>
        <button class="pill" data-usecase="ExternalBackup">💾 External</button>
        <button class="pill" data-usecase="Portable">🎒 Portable</button>
        <button class="pill" data-usecase="GamingWorkstation">🎮 Gaming / Creator</button>
      </div>
      <div class="toolbar">
        <input id="search" type="search" placeholder="Search brand, model, capacity, or part number..." />
        <label class="toggle"><input id="cmr-only" type="checkbox" /> <span id="t-cmr-only">✓ CMR Only (NAS Safe)</span></label>
        <select id="sort-by">
          <option value="per_tb" id="t-sort-pertb">Sort: Best $/TB</option>
          <option value="discount" id="t-sort-disc">Sort: Biggest Discount %</option>
          <option value="price_usd" id="t-sort-price">Sort: Lowest Price (USD)</option>
          <option value="capacity" id="t-sort-cap">Sort: Largest Capacity</option>
        </select>
      </div>
    </section>

    <div class="stats-bar" id="stats-bar"></div>
    <main class="grid" id="offers-grid"></main>

    <footer id="t-footer">
      Affiliate Disclosure: As an Amazon Associate and affiliate partner, we may earn a commission from qualifying purchases at no extra cost to you. Prices &amp; availability are refreshed daily.
    </footer>
  </div>

  <script>
    const REPORT = {report_json};
    document.getElementById("fx-info").textContent = "FX: " + REPORT.fx_source;

    const FLAGS = {{ US: "🇺🇸", TH: "🇹🇭", UK: "🇬🇧", DE: "🇩🇪", JP: "🇯🇵", GLOBAL: "🌐" }};

    const I18N = {{
      en: {{
        title: "💾 Worldwide Storage Deals Tracker",
        subtitle: "Compare live $/TB across HDD (4TB–24TB) & NVMe SSD in US, TH, UK, DE & JP.",
        updated: "Updated",
        top3: "🏆 Top 3 Best Value Today",
        topBestTb: "💎 Best $/TB Value",
        topDiscount: "🔥 Biggest Price Drop",
        topPick: "⭐ Top NAS / NVMe Pick",
        typeLabel: "Storage:",
        typeAll: "All Storage",
        regionLabel: "Region:",
        regAll: "🌍 All",
        usecaseLabel: "Use Case:",
        ucAll: "All",
        searchPh: "Search brand, model, capacity, or part number (e.g. IronWolf, 990 PRO, 24TB)...",
        cmrOnly: "✓ CMR Only (NAS Safe)",
        sortPerTb: "Sort: Best $/TB",
        sortDisc: "Sort: Biggest Discount %",
        sortPrice: "Sort: Lowest Price (USD)",
        sortCap: "Sort: Largest Capacity",
        cta: "Check Deal →",
        perTbUnit: "per TB (USD)",
        warranty: "Y Warranty",
        showing: "Showing",
        verifiedOffers: "verified offers",
        bestVal: "Best Value",
        noResults: "No matching drives found",
        noResultsSub: "Try clearing a filter or switching Region to All.",
        geoDetected: (r) => `📍 Auto-detected your region: <strong>${{FLAGS[r] || "🌐"}} ${{r}}</strong> — showing local store deals first.`,
        geoAll: "🌍 Viewing <strong>All Regions Worldwide</strong> (compare prices across US, TH, UK, DE & JP).",
        showAllBtn: "Show All Regions",
        resetGeoBtn: "Back to Local Region",
        footer: "Affiliate Disclosure: As an Amazon Associate and affiliate partner, we may earn a commission from qualifying purchases at no extra cost to you. Prices & availability are refreshed daily."
      }},
      th: {{
        title: "💾 เปรียบเทียบราคา HDD & NVMe SSD ทั่วโลก",
        subtitle: "เช็คราคาต่อ TB ($/TB) แบบรายวัน ครบทั้ง HDD 4TB–24TB และ NVMe SSD จากไทย, สหรัฐฯ, อังกฤษ, เยอรมนี และญี่ปุ่น",
        updated: "อัปเดตล่าสุด",
        top3: "🏆 Top 3 ดีลคุ้มที่สุดวันนี้",
        topBestTb: "💎 คุ้มสุดต่อ TB ($/TB)",
        topDiscount: "🔥 ลดราคาแรงที่สุด",
        topPick: "⭐ แนะนำสำหรับ NAS / NVMe",
        typeLabel: "ประเภท:",
        typeAll: "ทั้งหมด",
        regionLabel: "ประเทศ:",
        regAll: "🌍 ทุกประเทศ",
        usecaseLabel: "การใช้งาน:",
        ucAll: "ทั้งหมด",
        searchPh: "ค้นหาแบรนด์, รุ่น, ความจุ หรือรหัสสินค้า (เช่น IronWolf, 990 PRO, 20TB)...",
        cmrOnly: "✓ เฉพาะ CMR (เหมาะใส่ NAS)",
        sortPerTb: "เรียงตาม: ราคาต่อ TB ถูกสุด",
        sortDisc: "เรียงตาม: ลดราคา % มากสุด",
        sortPrice: "เรียงตาม: ราคาต่ำสุด (USD)",
        sortCap: "เรียงตาม: ความจุมากสุด",
        cta: "เช็คดีลที่ร้าน →",
        perTbUnit: "ต่อ TB (USD)",
        warranty: " ปี ประกัน",
        showing: "แสดงทั้งหมด",
        verifiedOffers: "รายการที่ตรวจสอบแล้ว",
        bestVal: "คุ้มสุดตอนนี้",
        noResults: "ไม่พบสินค้าที่ตรงกับตัวกรอง",
        noResultsSub: "ลองล้างตัวกรอง หรือกดเลือกดู 'ทุกประเทศ'",
        geoDetected: (r) => `📍 ตรวจพบประเทศของคุณอัตโนมัติ: <strong>${{FLAGS[r] || "🌐"}} ${{r}}</strong> — แสดงดีลจากร้านในประเทศก่อน`,
        geoAll: "🌍 กำลังดูราคา <strong>ทุกประเทศทั่วโลก</strong> (เทียบราคาข้าม US, ไทย, UK, เยอรมนี และญี่ปุ่น)",
        showAllBtn: "ดูทุกประเทศ",
        resetGeoBtn: "กลับไปประเทศของฉัน",
        footer: "หมายเหตุ Affiliate: ลิงก์ร้านค้าในหน้านี้เป็นลิงก์ Affiliate หากคุณสั่งซื้อผ่านลิงก์ เราอาจได้รับค่าคอมมิชชันโดยคุณไม่ต้องจ่ายเพิ่มใดๆ ราคาและโปรโมชั่นอัปเดตทุกวัน"
      }}
    }};

    function detectGeo() {{
      try {{
        const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || "";
        const lang = (navigator.language || "").toLowerCase();
        if (tz.includes("Bangkok") || lang.startsWith("th")) return {{ region: "TH", lang: "th" }};
        if (tz.includes("Tokyo") || lang.startsWith("ja")) return {{ region: "JP", lang: "en" }};
        if (tz.includes("London") || lang === "en-gb") return {{ region: "UK", lang: "en" }};
        if (tz.includes("Berlin") || tz.includes("Vienna") || lang.startsWith("de")) return {{ region: "DE", lang: "en" }};
        if (tz.startsWith("America/")) return {{ region: "US", lang: "en" }};
      }} catch (_) {{}}
      return {{ region: "ALL", lang: "en" }};
    }}

    const detected = detectGeo();
    let activeLang = detected.lang;
    let activeRegion = detected.region;
    let activeType = "ALL";
    let activeUseCase = "ALL";

    function fmtLocal(curr, val) {{
      if (curr === "USD") return "$" + val.toFixed(2);
      if (curr === "THB") return "฿" + Math.round(val).toLocaleString();
      if (curr === "GBP") return "£" + val.toFixed(2);
      if (curr === "EUR") return "€" + val.toFixed(2);
      if (curr === "JPY") return "¥" + Math.round(val).toLocaleString();
      return val.toFixed(2) + " " + curr;
    }}

    function applyLangUI() {{
      const t = I18N[activeLang];
      document.getElementById("t-title").textContent = t.title;
      document.getElementById("t-subtitle").textContent = t.subtitle;
      document.getElementById("t-updated").textContent = t.updated;
      document.getElementById("t-top3-title").textContent = t.top3;
      document.getElementById("t-type-label").textContent = t.typeLabel;
      document.getElementById("t-type-all").textContent = t.typeAll;
      document.getElementById("t-region-label").textContent = t.regionLabel;
      document.getElementById("t-reg-all").textContent = t.regAll;
      document.getElementById("t-usecase-label").textContent = t.usecaseLabel;
      document.getElementById("t-uc-all").textContent = t.ucAll;
      document.getElementById("search").placeholder = t.searchPh;
      document.getElementById("t-cmr-only").textContent = t.cmrOnly;
      document.getElementById("t-sort-pertb").textContent = t.sortPerTb;
      document.getElementById("t-sort-disc").textContent = t.sortDisc;
      document.getElementById("t-sort-price").textContent = t.sortPrice;
      document.getElementById("t-sort-cap").textContent = t.sortCap;
      document.getElementById("t-footer").textContent = t.footer;

      document.querySelectorAll(".lang-btn").forEach(b => {{
        b.classList.toggle("active", b.dataset.lang === activeLang);
      }});
      document.querySelectorAll("#region-filters .pill").forEach(b => {{
        b.classList.toggle("active", b.dataset.region === activeRegion);
      }});

      const geoText = document.getElementById("geo-text");
      const geoBtn = document.getElementById("geo-reset");
      if (activeRegion === "ALL") {{
        geoText.innerHTML = t.geoAll;
        if (detected.region !== "ALL") {{
          geoBtn.style.display = "inline-block";
          geoBtn.textContent = t.resetGeoBtn + " (" + detected.region + ")";
        }} else {{
          geoBtn.style.display = "none";
        }}
      }} else {{
        geoText.innerHTML = t.geoDetected(activeRegion);
        geoBtn.style.display = "inline-block";
        geoBtn.textContent = t.showAllBtn;
      }}
    }}

    function renderTop3(list) {{
      const t = I18N[activeLang];
      const section = document.getElementById("top3-section");
      const grid = document.getElementById("top3-grid");
      if (!list.length) {{
        section.style.display = "none";
        return;
      }}
      section.style.display = "block";

      const bestTb = [...list].sort((a, b) => a.price_per_tb_usd - b.price_per_tb_usd)[0];
      const bestDisc = [...list].sort((a, b) => (b.discount_pct || 0) - (a.discount_pct || 0))[0];
      const nasOrNvme = list.filter(o => o.use_case === "Nas" || o.use_case === "Enterprise" || o.drive_type === "NvmeSsd");
      const topPick = (nasOrNvme.length ? nasOrNvme : list).sort((a, b) => a.price_per_tb_usd - b.price_per_tb_usd)[0];

      const picks = [
        {{ cls: "gold", label: t.topBestTb, o: bestTb }},
        {{ cls: "fire", label: t.topDiscount, o: bestDisc }},
        {{ cls: "pro", label: t.topPick, o: topPick }},
      ];

      grid.innerHTML = picks.map(p => {{
        const o = p.o;
        const disc = o.discount_pct ? ` • -${{o.discount_pct.toFixed(0)}}%` : "";
        return `
          <div class="top-card ${{p.cls}}">
            <div>
              <div class="top-tag">${{p.label}}</div>
              <h4>${{o.brand}} ${{o.model}}</h4>
              <div style="font-size:0.8rem;color:var(--muted)">${{FLAGS[o.region] || "🌐"}} ${{o.store_name}} • ${{o.capacity_tb}}TB${{disc}}</div>
              <div class="top-metric">
                <span class="top-price">${{fmtLocal(o.currency, o.price_local)}}</span>
                <span class="top-pertb">$${{o.price_per_tb_usd.toFixed(2)}}/TB</span>
              </div>
            </div>
            <a class="cta-btn" href="${{o.affiliate_url}}" target="_blank" rel="nofollow sponsored noopener">${{t.cta}}</a>
          </div>
        `;
      }}).join("");
    }}

    function techBadge(tech) {{
      if (tech === "CMR") return `<span class="badge cmr">✓ CMR</span>`;
      if (tech === "SMR") return `<span class="badge smr">⚠ SMR</span>`;
      if (tech === "TlcDram") return `<span class="badge nvme">⚡ TLC + DRAM</span>`;
      return `<span class="badge">${{tech}}</span>`;
    }}

    function render() {{
      applyLangUI();
      const t = I18N[activeLang];
      const q = document.getElementById("search").value.trim().toLowerCase();
      const cmrOnly = document.getElementById("cmr-only").checked;
      const sortBy = document.getElementById("sort-by").value;

      let list = REPORT.offers.filter(o => {{
        if (activeType !== "ALL" && o.drive_type !== activeType) return false;
        if (activeRegion !== "ALL" && o.region !== activeRegion) return false;
        if (activeUseCase !== "ALL" && o.use_case !== activeUseCase) return false;
        if (cmrOnly && o.recording_tech !== "CMR") return false;
        if (q) {{
          const hay = (o.brand + " " + o.model + " " + o.part_number + " " + o.store_name + " " + o.capacity_tb + "tb " + o.drive_type).toLowerCase();
          if (!hay.includes(q)) return false;
        }}
        return true;
      }});

      renderTop3(list);

      list.sort((a, b) => {{
        if (sortBy === "discount") return (b.discount_pct || 0) - (a.discount_pct || 0);
        if (sortBy === "price_usd") return a.price_usd - b.price_usd;
        if (sortBy === "capacity") return b.capacity_tb - a.capacity_tb;
        return a.price_per_tb_usd - b.price_per_tb_usd;
      }});

      const best = list[0];
      document.getElementById("stats-bar").innerHTML =
        `<span>${{t.showing}} <strong>${{list.length}}</strong> ${{t.verifiedOffers}}</span>` +
        (best ? `<span>${{t.bestVal}}: <strong>$${{best.price_per_tb_usd.toFixed(2)}}/TB</strong> (${{best.brand}} ${{best.model}})</span>` : "");

      const grid = document.getElementById("offers-grid");
      if (!list.length) {{
        grid.innerHTML = `<div class="offer-card"><div class="info"><h3>${{t.noResults}}</h3><p class="highlight">${{t.noResultsSub}}</p></div></div>`;
        return;
      }}

      grid.innerHTML = list.map(o => {{
        const isNvme = o.drive_type === "NvmeSsd";
        const dealHtml = o.deal_badge ? `<span class="badge hot">${{o.deal_badge}}</span>` : "";
        const promoHtml = o.promo_label ? `<span class="badge">${{o.promo_label}}</span>` : "";
        const strikeHtml = o.list_price_local ? `<span class="strike">${{fmtLocal(o.currency, o.list_price_local)}}</span>` : "";
        const discHtml = o.discount_pct ? `<span class="discount">-${{o.discount_pct.toFixed(0)}}%</span>` : "";
        const hl = activeLang === "th" && o.highlight_th ? o.highlight_th : o.highlight;
        return `
          <article class="offer-card">
            <div class="per-tb ${{isNvme ? "nvme" : ""}}">
              <span class="val">$${{o.price_per_tb_usd.toFixed(2)}}</span>
              <span class="unit">${{t.perTbUnit}}</span>
            </div>
            <div class="info">
              <h3>${{o.brand}} ${{o.model}} <span class="part">${{o.part_number}}</span></h3>
              <div class="badges">
                <span class="badge">${{isNvme ? "⚡ NVMe" : "💿 HDD"}}</span>
                <span class="badge">${{o.capacity_tb}}TB</span>
                ${{techBadge(o.recording_tech)}}
                <span class="badge">${{o.speed_spec}}</span>
                <span class="badge">${{o.warranty_years}}${{t.warranty}}</span>
                ${{dealHtml}}
                ${{promoHtml}}
              </div>
              <p class="highlight">${{hl}}</p>
            </div>
            <div class="price-box">
              <div class="local-price">${{fmtLocal(o.currency, o.price_local)}}</div>
              <div>${{strikeHtml}}${{discHtml}}</div>
              <div class="usd-price">${{o.currency !== "USD" ? "≈ $" + o.price_usd.toFixed(0) + " USD" : "Direct USD"}}</div>
            </div>
            <div>
              <a class="cta-btn" href="${{o.affiliate_url}}" target="_blank" rel="nofollow sponsored noopener">
                ${{t.cta}}
              </a>
              <div class="store-sub">${{FLAGS[o.region] || "🌐"}} ${{o.store_name}}</div>
            </div>
          </article>
        `;
      }}).join("");
    }}

    document.querySelectorAll(".lang-btn").forEach(btn => {{
      btn.addEventListener("click", () => {{
        activeLang = btn.dataset.lang;
        render();
      }});
    }});

    document.getElementById("geo-reset").addEventListener("click", () => {{
      activeRegion = activeRegion === "ALL" ? detected.region : "ALL";
      render();
    }});

    document.querySelectorAll("#type-filters .pill").forEach(btn => {{
      btn.addEventListener("click", () => {{
        document.querySelectorAll("#type-filters .pill").forEach(b => b.classList.remove("active"));
        btn.classList.add("active");
        activeType = btn.dataset.type;
        render();
      }});
    }});

    document.querySelectorAll("#region-filters .pill").forEach(btn => {{
      btn.addEventListener("click", () => {{
        document.querySelectorAll("#region-filters .pill").forEach(b => b.classList.remove("active"));
        btn.classList.add("active");
        activeRegion = btn.dataset.region;
        render();
      }});
    }});

    document.querySelectorAll("#usecase-filters .pill").forEach(btn => {{
      btn.addEventListener("click", () => {{
        document.querySelectorAll("#usecase-filters .pill").forEach(b => b.classList.remove("active"));
        btn.classList.add("active");
        activeUseCase = btn.dataset.usecase;
        render();
      }});
    }});

    document.getElementById("search").addEventListener("input", render);
    document.getElementById("cmr-only").addEventListener("change", render);
    document.getElementById("sort-by").addEventListener("change", render);

    render();
  </script>
</body>
</html>
"##,
        updated = updated_str,
        report_json = embedded_json
    );

    fs::write(path, html)?;
    Ok(())
}
