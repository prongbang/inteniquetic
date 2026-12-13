import { chromium } from "playwright";
import * as fs from "node:fs";
import * as path from "node:path";

const AUTH_FILE = path.join(import.meta.dir, "auth.json");

interface ProductItem {
  title: string;
  price: string;
  sold: string;
  url: string;
}

async function main() {
  const args = process.argv.slice(2);
  const jsonMode = args.includes("--json");
  const keyword = args.filter((a) => a !== "--json").join(" ").trim();

  if (!keyword) {
    console.error('Usage: bun run search.ts "<keyword>" [--json]');
    process.exit(1);
  }

  if (!fs.existsSync(AUTH_FILE)) {
    console.error("❌ ไม่พบไฟล์ auth.json กรุณารัน `bun run login.ts` ก่อน");
    process.exit(1);
  }

  const browser = await chromium.launch({ headless: true });
  const context = await browser.newContext({
    storageState: AUTH_FILE,
    viewport: { width: 1280, height: 800 },
  });
  const page = await context.newPage();

  const searchUrl = `https://shopee.co.th/search?keyword=${encodeURIComponent(keyword)}`;
  await page.goto(searchUrl, { waitUntil: "domcontentloaded" });

  // Wait for product cards to render
  await page.waitForSelector('a[href*="-i."]', { timeout: 15000 }).catch(() => null);
  await page.waitForTimeout(2000);

  const products: ProductItem[] = await page.evaluate(() => {
    const links = Array.from(document.querySelectorAll<HTMLAnchorElement>('a[href*="-i."]'));
    const seen = new Set<string>();
    const results: ProductItem[] = [];

    for (const a of links) {
      const href = a.href.split("?")[0];
      if (!href || seen.has(href)) continue;
      seen.add(href);

      const text = (a.innerText || "").split("\n").map((s) => s.trim()).filter(Boolean);
      if (text.length === 0) continue;

      const priceLine = text.find((t) => t.includes("฿")) || "-";
      const soldLine = text.find((t) => t.includes("ขายแล้ว")) || "-";
      const title = text[0] || "-";

      results.push({
        title,
        price: priceLine,
        sold: soldLine,
        url: href,
      });

      if (results.length >= 10) break;
    }
    return results;
  });

  await browser.close();

  if (jsonMode) {
    console.log(JSON.stringify(products, null, 2));
    return;
  }

  if (products.length === 0) {
    console.log("⚠️ ไม่พบสินค้า (อาจติด Captcha หรือ Session หมดอายุ ลองรัน login.ts ใหม่)");
    return;
  }

  console.log(`\n🔍 ผลการค้นหา "${keyword}" (${products.length} รายการแรก):\n`);
  console.table(
    products.map((p) => ({
      ชื่อสินค้า: p.title.slice(0, 45) + (p.title.length > 45 ? "..." : ""),
      ราคา: p.price,
      ยอดขาย: p.sold,
      URL: p.url,
    }))
  );
}

main().catch((err) => {
  console.error("❌ Error:", err);
  process.exit(1);
});
