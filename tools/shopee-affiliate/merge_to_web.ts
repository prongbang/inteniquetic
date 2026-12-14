import * as fs from "node:fs";
import * as path from "node:path";

const ROOT = path.resolve(import.meta.dir, "../..");
const CATALOG_FILE = path.join(ROOT, "server/config/catalog.json");
const SHOPEE_FILE = path.join(ROOT, "server/data/shopee_offers.json");
const LAZADA_FILE = path.join(ROOT, "server/data/lazada_offers.json");
const AMAZON_US_FILE = path.join(ROOT, "server/data/amazon_us_offers.json");
const WEB_DEALS_FILE = path.join(ROOT, "public/data/hdd-deals.json");

const THB_PER_USD = 34.0;

const AMAZON_TAGS: Record<string, string | undefined> = {
  "amazon.com": process.env.AMAZON_TAG_US || "techvaluepro-20",
  "amazon.co.uk": process.env.AMAZON_TAG_UK,
  "amazon.de": process.env.AMAZON_TAG_DE,
  "amazon.co.jp": process.env.AMAZON_TAG_JP,
};

function applyAmazonTag(rawUrl: string): string {
  try {
    const parsed = new URL(rawUrl);
    const host = parsed.hostname.toLowerCase();
    for (const [domain, tag] of Object.entries(AMAZON_TAGS)) {
      if (tag && (host === domain || host.endsWith(`.${domain}`))) {
        parsed.searchParams.set("tag", tag);
        return parsed.toString();
      }
    }
  } catch {
    // ignore invalid URL
  }
  return rawUrl;
}

interface CatalogItem {
  part_number: string;
  drive_type: string;
  brand: string;
  model: string;
  capacity_tb: number;
  form_factor: string;
  recording_tech: string;
  speed_spec: string;
  warranty_years: number;
  use_case: string;
  highlight: string;
  highlight_th?: string | null;
}

interface SyncedOffer {
  part_number: string;
  title: string;
  price_thb?: number;
  price_usd?: number;
  product_url: string;
  affiliate_url: string;
  synced_at: string;
}

function loadSynced(filePath: string): SyncedOffer[] {
  if (!fs.existsSync(filePath)) return [];
  try {
    return JSON.parse(fs.readFileSync(filePath, "utf8"));
  } catch {
    return [];
  }
}

function main() {
  const catalog: CatalogItem[] = JSON.parse(fs.readFileSync(CATALOG_FILE, "utf8"));
  const byPart = new Map(catalog.map((c) => [c.part_number, c]));

  const existingReport = fs.existsSync(WEB_DEALS_FILE)
    ? JSON.parse(fs.readFileSync(WEB_DEALS_FILE, "utf8"))
    : { generated_at: new Date().toISOString(), fx_source: "manual-fallback (34 THB/USD)", total_offers: 0, offers: [] };

  const hasAmazonUsSync = fs.existsSync(AMAZON_US_FILE) && loadSynced(AMAZON_US_FILE).length > 0;

  const preservedOffers = (existingReport.offers || [])
    .filter((o: { provider?: string; store_name?: string }) => {
      if (o.provider === "shopee-playwright-sync" || o.provider === "lazada-playwright-sync" || o.provider === "amazon-us-playwright-sync") {
        return false;
      }
      if (hasAmazonUsSync && o.store_name === "Amazon US") {
        return false;
      }
      return true;
    })
    .map((o: { affiliate_url?: string }) =>
      o.affiliate_url ? { ...o, affiliate_url: applyAmazonTag(o.affiliate_url) } : o
    );

  const syncedOffers: Record<string, unknown>[] = [];

  const sources = [
    { file: SHOPEE_FILE, provider: "shopee-playwright-sync", store_name: "Shopee TH", region: "TH", currency: "THB", promo_label: "Shopee Affiliate Deal" },
    { file: LAZADA_FILE, provider: "lazada-playwright-sync", store_name: "Lazada TH", region: "TH", currency: "THB", promo_label: "Lazada Affiliate Deal" },
    { file: AMAZON_US_FILE, provider: "amazon-us-playwright-sync", store_name: "Amazon US", region: "US", currency: "USD", promo_label: "Amazon US Affiliate" },
  ];

  for (const src of sources) {
    for (const item of loadSynced(src.file)) {
      const meta = byPart.get(item.part_number);
      if (!meta || !item.affiliate_url.startsWith("https://")) continue;

      const isUsd = src.currency === "USD";
      const priceLocal = isUsd ? (item.price_usd ?? 0) : (item.price_thb ?? 0);
      if (priceLocal <= 0) continue;

      const priceUsd = isUsd ? priceLocal : Number((priceLocal / THB_PER_USD).toFixed(2));
      const pricePerTbUsd = Number((priceUsd / Math.max(meta.capacity_tb, 0.1)).toFixed(2));

      syncedOffers.push({
        part_number: meta.part_number,
        drive_type: meta.drive_type,
        brand: meta.brand,
        model: meta.model,
        capacity_tb: meta.capacity_tb,
        form_factor: meta.form_factor,
        recording_tech: meta.recording_tech,
        speed_spec: meta.speed_spec,
        warranty_years: meta.warranty_years,
        use_case: meta.use_case,
        highlight: meta.highlight,
        highlight_th: meta.highlight_th ?? null,
        provider: src.provider,
        store_name: src.store_name,
        region: src.region,
        currency: src.currency,
        price_local: priceLocal,
        list_price_local: null,
        discount_pct: null,
        price_usd: priceUsd,
        price_per_tb_usd: pricePerTbUsd,
        avg_30d_usd: priceUsd,
        is_30d_low: false,
        deal_badge: "🔗 Affiliate Sync",
        promo_label: src.promo_label,
        in_stock: true,
        affiliate_url: item.affiliate_url,
        fetched_at: item.synced_at,
      });
    }
  }

  const mergedOffers = [...syncedOffers, ...preservedOffers];
  const nextReport = {
    generated_at: new Date().toISOString(),
    fx_source: existingReport.fx_source || "manual-fallback (34 THB/USD)",
    total_offers: mergedOffers.length,
    offers: mergedOffers,
  };

  fs.writeFileSync(WEB_DEALS_FILE, JSON.stringify(nextReport, null, 2), "utf8");
  console.log(`✅ Merged ${syncedOffers.length} synced affiliate offers into ${WEB_DEALS_FILE} (total: ${mergedOffers.length})`);
}

main();
