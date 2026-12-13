import { chromium } from "playwright";
import * as fs from "node:fs";
import * as path from "node:path";

const AUTH_FILE = path.join(import.meta.dir, "auth.json");
const OFFERS_FILE = path.resolve(import.meta.dir, "../../server/data/shopee_offers.json");

interface SyncedShopeeOffer {
  part_number: string;
  title: string;
  price_thb: number;
  product_url: string;
  affiliate_url: string;
  synced_at: string;
}

type LinkStatus = "OK" | "OUT_OF_STOCK" | "NOT_FOUND" | "BLOCKED";

async function main() {
  if (!fs.existsSync(OFFERS_FILE)) {
    console.error(`❌ ไม่พบไฟล์ ${OFFERS_FILE} กรุณารัน sync_catalog.ts ก่อน`);
    process.exit(1);
  }
  if (!fs.existsSync(AUTH_FILE)) {
    console.error("❌ ไม่พบไฟล์ auth.json กรุณารัน `bun run login.ts` ก่อน");
    process.exit(1);
  }

  const prune = process.argv.includes("--prune");
  const headed = process.argv.includes("--headed");
  const offers: SyncedShopeeOffer[] = JSON.parse(fs.readFileSync(OFFERS_FILE, "utf8"));

  const browser = await chromium.launch({ headless: !headed });
  const context = await browser.newContext({
    storageState: AUTH_FILE,
    viewport: { width: 1280, height: 800 },
  });
  const page = await context.newPage();

  const report: Array<{
    part_number: string;
    status: LinkStatus;
    saved_price: number;
    current_price: string;
    affiliate_url: string;
  }> = [];

  const validOffers: SyncedShopeeOffer[] = [];

  for (const offer of offers) {
    const targetUrl = offer.affiliate_url || offer.product_url;
    await page.goto(targetUrl, { waitUntil: "domcontentloaded" });
    await page.waitForTimeout(2000);

    const finalUrl = page.url();
    if (finalUrl.includes("login") || finalUrl.includes("verify") || finalUrl.includes("captcha")) {
      report.push({
        part_number: offer.part_number,
        status: "BLOCKED",
        saved_price: offer.price_thb,
        current_price: "-",
        affiliate_url: offer.affiliate_url,
      });
      validOffers.push(offer);
      continue;
    }

    const check = await page.evaluate(() => {
      const text = document.body.innerText || "";
      const notFound =
        text.includes("ไม่พบสินค้า") ||
        text.includes("สินค้าถูกลบ") ||
        text.includes("Page Not Found") ||
        text.includes("Product doesn't exist");
      const outOfStock =
        text.includes("สินค้าหมด") ||
        text.includes("Out of Stock") ||
        text.includes("Sold Out");
      const priceMatch = text.replace(/\s+/g, " ").match(/฿\s*([\d,]+(?:\.\d+)?)/);
      return {
        notFound,
        outOfStock,
        currentPrice: priceMatch ? priceMatch[1] : "-",
      };
    });

    let status: LinkStatus = "OK";
    if (check.notFound) status = "NOT_FOUND";
    else if (check.outOfStock) status = "OUT_OF_STOCK";

    if (status === "OK") {
      validOffers.push(offer);
    }

    report.push({
      part_number: offer.part_number,
      status,
      saved_price: offer.price_thb,
      current_price: check.currentPrice,
      affiliate_url: offer.affiliate_url,
    });
  }

  await browser.close();

  console.table(report);

  if (prune) {
    fs.writeFileSync(OFFERS_FILE, JSON.stringify(validOffers, null, 2), "utf8");
    console.log(`🧹 ลบลิงก์ที่เสีย/หมดออกแล้ว เหลือ ${validOffers.length}/${offers.length} รายการ`);
  }
}

main().catch((err) => {
  console.error("❌ Error:", err);
  process.exit(1);
});
