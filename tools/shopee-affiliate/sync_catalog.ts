import { chromium, type Page } from "playwright";
import * as fs from "node:fs";
import * as path from "node:path";

const AUTH_FILE = path.join(import.meta.dir, "auth.json");
const CATALOG_FILE = path.resolve(import.meta.dir, "../../server/config/catalog.json");
const OUTPUT_FILE = path.resolve(import.meta.dir, "../../server/data/shopee_offers.json");

interface CatalogItem {
  part_number: string;
  brand: string;
  model: string;
  search_keywords?: string;
}

interface SyncedShopeeOffer {
  part_number: string;
  title: string;
  price_thb: number;
  product_url: string;
  affiliate_url: string;
  synced_at: string;
}

function parsePrice(raw: string): number | null {
  const match = raw.replace(/,/g, "").match(/(\d+(?:\.\d+)?)/);
  return match ? Number(match[1]) : null;
}

async function searchTopProduct(page: Page, keyword: string) {
  const url = `https://shopee.co.th/search?keyword=${encodeURIComponent(keyword)}`;
  await page.goto(url, { waitUntil: "domcontentloaded" });

  // Detect login/captcha redirect
  const currentUrl = page.url();
  if (currentUrl.includes("login") || currentUrl.includes("verify") || currentUrl.includes("captcha")) {
    console.log(`   ⚠️ ถูก Redirect ไปหน้า: ${currentUrl} (ลองรันด้วย --headed หรือ login.ts ใหม่)`);
    return null;
  }

  await page.waitForSelector('a[href*="-i."]', { timeout: 15000 }).catch(() => null);
  await page.waitForTimeout(2000);

  return page.evaluate(() => {
    const links = Array.from(document.querySelectorAll<HTMLAnchorElement>('a[href*="-i."]'));
    for (const a of links) {
      const href = a.href.split("?")[0];
      const fullText = (a.innerText || "").replace(/\s+/g, " ").trim();
      const priceMatch = fullText.match(/฿\s*([\d,]+(?:\.\d+)?)/);
      const lines = (a.innerText || "").split("\n").map((s) => s.trim()).filter(Boolean);
      if (href && priceMatch && lines[0]) {
        return { title: lines[0], priceRaw: priceMatch[1], url: href };
      }
    }
    return null;
  });
}

async function convertToAffiliateLink(page: Page, productUrl: string, subId: string): Promise<string | null> {
  await page.goto("https://affiliate.shopee.co.th/offer/custom_link", {
    waitUntil: "domcontentloaded",
  });

  const urlInput = page.locator("textarea, input[placeholder*='http'], input[placeholder*='ลิงก์']").first();
  await urlInput.waitFor({ state: "visible", timeout: 15000 });
  await urlInput.fill(productUrl);

  const subIdInput = page.locator("input[placeholder*='Sub_id'], input[placeholder*='sub_id']").first();
  if (await subIdInput.isVisible().catch(() => false)) {
    await subIdInput.fill(subId);
  }

  const getLinkBtn = page
    .locator("button:has-text('รับลิงค์'), button:has-text('รับลิงก์'), button:has-text('สร้างลิงก์'), button:has-text('Get Link'), button[type='submit']")
    .first();
  await getLinkBtn.click();

  await page
    .locator("textarea:has-text('s.shopee.co.th'), input[value*='s.shopee.co.th'], a[href*='s.shopee.co.th']")
    .first()
    .waitFor({ state: "visible", timeout: 15000 })
    .catch(() => null);

  return page.evaluate(() => {
    const match = document.body.innerText.match(/https:\/\/s\.shopee\.co\.th\/[A-Za-z0-9]+/);
    if (match) return match[0];
    const inputs = Array.from(document.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>("input, textarea"));
    for (const el of inputs) {
      if (el.value && el.value.includes("s.shopee.co.th")) return el.value.trim();
    }
    return null;
  });
}

async function main() {
  if (!fs.existsSync(AUTH_FILE)) {
    console.error("❌ ไม่พบไฟล์ auth.json กรุณารัน `bun run login.ts` ก่อน");
    process.exit(1);
  }

  const limitArg = process.argv.find((a) => a.startsWith("--limit="));
  const limit = limitArg ? Number(limitArg.split("=")[1]) : Infinity;
  const headed = process.argv.includes("--headed");

  const catalog: CatalogItem[] = JSON.parse(fs.readFileSync(CATALOG_FILE, "utf8"));
  const targets = catalog.slice(0, limit);

  const browser = await chromium.launch({ headless: !headed });
  const context = await browser.newContext({
    storageState: AUTH_FILE,
    viewport: { width: 1280, height: 800 },
  });
  const page = await context.newPage();

  const results: SyncedShopeeOffer[] = [];
  for (const item of targets) {
    const query = `${item.brand} ${item.model}`;
    console.log(`🔍 [${item.part_number}] Searching: ${query}`);

    const found = await searchTopProduct(page, query);
    if (!found) {
      console.log(`   ⚠️ ไม่พบสินค้า`);
      continue;
    }

    const price = parsePrice(found.priceRaw);
    if (!price) {
      console.log(`   ⚠️ แปลงราคาไม่ได้: ${found.priceRaw}`);
      continue;
    }

    const affUrl = await convertToAffiliateLink(page, found.url, item.part_number);
    if (!affUrl) {
      console.log(`   ⚠️ แปลง Affiliate Link ไม่สำเร็จ`);
      continue;
    }

    console.log(`   ✅ ฿${price} -> ${affUrl}`);
    results.push({
      part_number: item.part_number,
      title: found.title,
      price_thb: price,
      product_url: found.url,
      affiliate_url: affUrl,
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
