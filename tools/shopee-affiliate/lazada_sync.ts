import { chromium, type Page } from "playwright";
import * as fs from "node:fs";
import * as path from "node:path";

const AUTH_FILE = path.join(import.meta.dir, "lazada_auth.json");
const CATALOG_FILE = path.resolve(import.meta.dir, "../../server/config/catalog.json");
const OUTPUT_FILE = path.resolve(import.meta.dir, "../../server/data/lazada_offers.json");

interface CatalogItem {
  part_number: string;
  brand: string;
  model: string;
}

interface SyncedLazadaOffer {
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
  const url = `https://www.lazada.co.th/catalog/?q=${encodeURIComponent(keyword)}`;
  await page.goto(url, { waitUntil: "domcontentloaded" });

  const currentUrl = page.url();
  if (currentUrl.includes("login") || currentUrl.includes("verify") || currentUrl.includes("captcha")) {
    console.log(`   ⚠️ ถูก Redirect ไปหน้า: ${currentUrl} (ลองรันด้วย --headed หรือ lazada_login.ts ใหม่)`);
    return null;
  }

  await page.waitForSelector('a[href*="/products/"]', { timeout: 15000 }).catch(() => null);
  await page.waitForTimeout(2000);

  return page.evaluate(() => {
    const cards = Array.from(document.querySelectorAll<HTMLElement>('[data-qa-locator="product-item"], div[data-tracking="product-card"]'));
    for (const card of cards) {
      const link = card.querySelector<HTMLAnchorElement>('a[href*="/products/"]');
      if (!link) continue;
      const href = link.href.split("?")[0];
      const fullText = (card.innerText || "").replace(/\s+/g, " ").trim();
      const priceMatch = fullText.match(/฿\s*([\d,]+(?:\.\d+)?)/);
      const titleEl = card.querySelector<HTMLElement>('a[title], [data-qa-locator="product-item-title"]');
      const title = titleEl?.getAttribute("title") || titleEl?.innerText?.trim() || link.innerText?.trim() || "";
      if (href && priceMatch && title) {
        return { title, priceRaw: priceMatch[1], url: href };
      }
    }
    return null;
  });
}

async function convertToAffiliateLink(page: Page, productUrl: string): Promise<string | null> {
  await page.goto("https://adsense.lazada.co.th/", {
    waitUntil: "commit",
    timeout: 60000,
  });
  await page.waitForTimeout(4000);

  const currentUrl = page.url();
  if (currentUrl.includes("login") || currentUrl.includes("passport")) {
    console.log(`   ⚠️ Session Lazada หมดอายุ (${currentUrl}) กรุณารัน lazada_login.ts ใหม่`);
    return null;
  }

  const urlInput = page.locator("input[placeholder='Paste page url here'], input[placeholder*='url' i], textarea").first();
  if (!(await urlInput.isVisible({ timeout: 2000 }).catch(() => false))) {
    const linkConvertor = page.locator("text=Link Convertor").first();
    if (await linkConvertor.isVisible({ timeout: 5000 }).catch(() => false)) {
      await linkConvertor.click();
    }
  }

  await urlInput.waitFor({ state: "visible", timeout: 15000 });
  await urlInput.fill(productUrl);

  const getLinkBtn = page
    .locator("button:has-text('Confirm Convert'), button:has-text('Get Link'), button:has-text('Generate')")
    .first();
  await getLinkBtn.click();

  await page.waitForFunction(
    () => /https:\/\/s\.lazada\.co\.th\/[^\s]+/.test(document.body.innerText),
    null,
    { timeout: 15000 }
  ).catch(() => null);

  return page.evaluate(() => {
    const match = document.body.innerText.match(/https:\/\/s\.lazada\.co\.th\/[^\s]+/);
    if (match) return match[0];
    const inputs = Array.from(document.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>("input, textarea"));
    for (const el of inputs) {
      if (el.value && el.value.includes("s.lazada.co.th")) return el.value.trim();
    }
    return null;
  });
}

async function main() {
  if (!fs.existsSync(AUTH_FILE)) {
    console.error("❌ ไม่พบไฟล์ lazada_auth.json กรุณารัน `bun run lazada_login.ts` ก่อน");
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

  const results: SyncedLazadaOffer[] = [];
  for (const item of targets) {
    const query = `${item.brand} ${item.model}`;
    console.log(`🔍 [${item.part_number}] Searching Lazada: ${query}`);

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

    const affUrl = await convertToAffiliateLink(page, found.url);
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
