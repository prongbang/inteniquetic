import { chromium } from "playwright";
import * as fs from "node:fs";
import * as path from "node:path";

const AUTH_FILE = path.join(import.meta.dir, "auth.json");

async function main() {
  const args = process.argv.slice(2);
  const productUrl = args.find((a) => a.startsWith("http"));
  const subIdArg = args.find((a) => a.startsWith("--sub_id="));
  const subId = subIdArg ? subIdArg.split("=")[1] : "";

  if (!productUrl) {
    console.error('Usage: bun run convert.ts "<shopee-product-url>" [--sub_id=my_tag]');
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

  await page.goto("https://affiliate.shopee.co.th/offer/custom_link", {
    waitUntil: "domcontentloaded",
  });

  // Fill product URL into the custom link textarea/input
  const urlInput = page.locator("textarea, input[placeholder*='http'], input[placeholder*='ลิงก์']").first();
  await urlInput.waitFor({ state: "visible", timeout: 15000 });
  await urlInput.fill(productUrl);

  if (subId) {
    const subIdInput = page.locator("input[placeholder*='Sub_id'], input[placeholder*='sub_id']").first();
    if (await subIdInput.isVisible().catch(() => false)) {
      await subIdInput.fill(subId);
    }
  }

  // Click Get Link button
  const getLinkBtn = page
    .locator("button:has-text('รับลิงค์'), button:has-text('รับลิงก์'), button:has-text('สร้างลิงก์'), button:has-text('Get Link'), button[type='submit']")
    .first();
  await getLinkBtn.click();

  // Wait for generated short link (s.shopee.co.th)
  const resultLocator = page.locator("textarea:has-text('s.shopee.co.th'), input[value*='s.shopee.co.th'], a[href*='s.shopee.co.th']").first();
  await resultLocator.waitFor({ state: "visible", timeout: 15000 }).catch(() => null);

  const shortLink = await page.evaluate(() => {
    const text = document.body.innerText;
    const match = text.match(/https:\/\/s\.shopee\.co\.th\/[A-Za-z0-9]+/);
    if (match) return match[0];
    const inputs = Array.from(document.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>("input, textarea"));
    for (const el of inputs) {
      if (el.value && el.value.includes("s.shopee.co.th")) return el.value.trim();
    }
    return null;
  });

  await browser.close();

  if (!shortLink) {
    console.error("❌ ไม่สามารถสร้างลิงก์ได้ (Session อาจหมดอายุ หรือ Selector หน้าเว็บเปลี่ยน)");
    process.exit(1);
  }

  console.log(shortLink);
}

main().catch((err) => {
  console.error("❌ Error:", err);
  process.exit(1);
});
