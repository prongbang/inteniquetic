import { chromium, type Page } from "playwright";
import * as fs from "node:fs";
import * as path from "node:path";

const ROOT = path.resolve(import.meta.dir, "../..");
const CATALOG_FILE = path.join(ROOT, "server/config/catalog.json");
const OUTPUT_FILE = path.join(ROOT, "server/data/amazon_us_offers.json");
const AMAZON_TAG_US = process.env.AMAZON_TAG_US || "techvaluepro-20";

interface CatalogItem {
  part_number: string;
  brand: string;
  model: string;
  capacity_tb: number;
}

interface SyncedAmazonOffer {
  part_number: string;
  asin: string;
  title: string;
  price_usd: number;
  product_url: string;
  affiliate_url: string;
  synced_at: string;
}

function parseUsdPrice(raw: string): number | null {
  const match = raw.replace(/,/g, "").match(/(\d+(?:\.\d+)?)/);
  return match ? Number(match[1]) : null;
}

async function searchTopAmazonProduct(page: Page, keyword: string) {
  const url = `https://www.amazon.com/s?k=${encodeURIComponent(keyword)}`;
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 45000 });

  const bodyText = await page.evaluate(() => document.body.innerText || "");
  if (bodyText.includes("Enter the characters you see below") || bodyText.includes("Type the characters you see in this image")) {
    console.log("   ⚠️ Amazon แสดง Captcha (ลองรันด้วย --headed แล้วแก้ Captcha 1 ครั้ง)");
    return null;
  }

  await page.waitForSelector('div[data-component-type="s-search-result"][data-asin]', { timeout: 12000 }).catch(() => null);

  return page.evaluate(() => {
    const cards = Array.from(
      document.querySelectorAll<HTMLElement>('div[data-component-type="s-search-result"][data-asin]')
    );
    for (const card of cards) {
      const asin = (card.getAttribute("data-asin") || "").trim();
      if (!asin) continue;
      const priceEl = card.querySelector<HTMLElement>(".a-price .a-offscreen");
      const priceRaw = priceEl?.textContent?.trim() || "";
      if (!priceRaw.includes("$") && !priceRaw.includes("THB")) continue;
      const titleEl = card.querySelector<HTMLElement>("h2 span");
      const title = titleEl?.textContent?.trim() || "";
      if (asin && priceRaw && title) {
        return { asin, title, priceRaw };
      }
    }
    return null;
  });
}

async function main() {
  const limitArg = process.argv.find((a) => a.startsWith("--limit="));
  const limit = limitArg ? Number(limitArg.split("=")[1]) : Infinity;
  const headed = process.argv.includes("--headed");

  const catalog: CatalogItem[] = JSON.parse(fs.readFileSync(CATALOG_FILE, "utf8"));
  const targets = catalog.slice(0, limit);

  const browser = await chromium.launch({ headless: !headed });
  const context = await browser.newContext({
    locale: "en-US",
    viewport: { width: 1280, height: 800 },
    userAgent:
      "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
  });
  await context.addCookies([
    { name: "i18n-prefs", value: "USD", domain: ".amazon.com", path: "/" },
  ]);
  const page = await context.newPage();

  const results: SyncedAmazonOffer[] = [];
  for (const item of targets) {
    const query = `${item.brand} ${item.model}`;
    console.log(`🔍 [${item.part_number}] Searching Amazon US: ${query}`);

    const found = await searchTopAmazonProduct(page, query);
    if (!found) {
      console.log("   ⚠️ ไม่พบสินค้าหรือไม่มีราคา USD");
      continue;
    }

    const parsed = parseUsdPrice(found.priceRaw);
    if (!parsed) {
      console.log(`   ⚠️ แปลงราคาไม่ได้: ${found.priceRaw}`);
      continue;
    }
    const price = found.priceRaw.includes("THB") ? Number((parsed / 34.0).toFixed(2)) : parsed;

    const productUrl = `https://www.amazon.com/dp/${found.asin}`;
    const affiliateUrl = `${productUrl}?tag=${AMAZON_TAG_US}`;
    console.log(`   ✅ $${price} -> ${affiliateUrl}`);

    results.push({
      part_number: item.part_number,
      asin: found.asin,
      title: found.title,
      price_usd: price,
      product_url: productUrl,
      affiliate_url: affiliateUrl,
      synced_at: new Date().toISOString(),
    });
  }

  await browser.close();

  fs.mkdirSync(path.dirname(OUTPUT_FILE), { recursive: true });
  fs.writeFileSync(OUTPUT_FILE, JSON.stringify(results, null, 2), "utf8");
  console.log(`\n💾 บันทึก ${results.length} รายการลง ${OUTPUT_FILE}`);
}

main().catch((err) => {
  console.error("❌ Error:", err);
  process.exit(1);
});
