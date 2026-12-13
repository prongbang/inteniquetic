import { chromium } from "playwright";
import * as readline from "node:readline/promises";
import { stdin as input, stdout as output } from "node:process";
import * as path from "node:path";

const AUTH_FILE = path.join(import.meta.dir, "auth.json");

async function main() {
  console.log("🚀 Opening Shopee Affiliate Portal for manual login...");
  const browser = await chromium.launch({ headless: false });
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
  });
  const page = await context.newPage();

  await page.goto("https://affiliate.shopee.co.th/", {
    waitUntil: "domcontentloaded",
  });

  const rl = readline.createInterface({ input, output });
  await rl.question(
    "\n👉 กรุณาล็อกอินในหน้าต่าง Browser ให้เรียบร้อย (สแกน QR / OTP) แล้วกลับมาที่ Terminal นี้เพื่อกด [Enter]..."
  );
  rl.close();

  await context.storageState({ path: AUTH_FILE });
  console.log(`✅ บันทึก Session เรียบร้อยที่: ${AUTH_FILE}`);

  await browser.close();
}

main().catch((err) => {
  console.error("❌ Error:", err);
  process.exit(1);
});
