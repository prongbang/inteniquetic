#[allow(dead_code)]
pub mod affiliate;
#[allow(dead_code)]
pub mod config;
#[allow(dead_code)]
pub mod fx;
#[allow(dead_code)]
pub mod models;
#[allow(dead_code)]
pub mod providers;
#[allow(dead_code)]
pub mod report;
#[allow(dead_code)]
pub mod storage;

use crate::tracker::affiliate::build_affiliate_url;
use crate::tracker::config::{load_catalog, AppConfig};
use crate::tracker::fx::FxRates;
use crate::tracker::models::{DailyReport, EnrichedOffer, HddCatalogItem, PriceHistoryEntry};
use crate::tracker::providers::aliexpress::AliExpressAffiliateProvider;
use crate::tracker::providers::amazon::AmazonCreatorsProvider;
use crate::tracker::providers::demo::DemoSnapshotProvider;
use crate::tracker::providers::lazada::LazadaAffiliateProvider;
use crate::tracker::providers::shopee::ShopeeAffiliateProvider;
use crate::tracker::providers::PriceProvider;
use crate::tracker::storage::{append_history, load_30d_stats};
use anyhow::Result;
use chrono::Utc;
use reqwest::Client;
use std::collections::HashMap;
use std::time::Duration;

fn compute_deal_badge(discount_pct: Option<f64>, is_30d_low: bool, price_per_tb_usd: f64) -> Option<String> {
    if is_30d_low && discount_pct.unwrap_or(0.0) >= 15.0 {
        return Some("🔥 30d Low & Hot Deal".to_string());
    }
    if let Some(d) = discount_pct {
        if d >= 20.0 {
            return Some(format!("🔥 -{:.0}% Off", d));
        }
        if d >= 10.0 {
            return Some(format!("📉 -{:.0}% Promo", d));
        }
    }
    if price_per_tb_usd <= 26.0 {
        return Some("💎 Best $/TB".to_string());
    }
    None
}

pub async fn run_sync() -> Result<()> {
    let cfg = AppConfig::from_env();
    let catalog = load_catalog("config/catalog.json")?;
    let catalog_map: HashMap<String, &HddCatalogItem> = catalog
        .iter()
        .map(|item| (item.part_number.clone(), item))
        .collect();

    let client = Client::builder()
        .user_agent("hdd-price-tracker/0.1 (+https://github.com/your-org/hdd-price-tracker)")
        .timeout(Duration::from_secs(15))
        .build()?;

    println!("Fetching daily FX rates...");
    let fx = FxRates::fetch_live(&client).await;
    println!("FX source: {}", fx.source);

    let mut active_providers: Vec<Box<dyn PriceProvider>> = Vec::new();

    if let (Some(cid), Some(csec)) = (cfg.amazon_client_id.clone(), cfg.amazon_client_secret.clone()) {
        active_providers.push(Box::new(AmazonCreatorsProvider::new(
            client.clone(),
            cid,
            csec,
            cfg.amazon_marketplaces.clone(),
            cfg.affiliate.amazon_tags.clone(),
        )));
    }

    if let (Some(aid), Some(asec)) = (cfg.shopee_app_id.clone(), cfg.shopee_app_secret.clone()) {
        active_providers.push(Box::new(ShopeeAffiliateProvider::new(
            client.clone(),
            aid,
            asec,
            cfg.shopee_region.clone(),
        )));
    }

    if let (Some(key), Some(sec)) = (cfg.lazada_app_key.clone(), cfg.lazada_app_secret.clone()) {
        active_providers.push(Box::new(LazadaAffiliateProvider::new(
            client.clone(),
            key,
            sec,
            cfg.lazada_region.clone(),
        )));
    }

    if let (Some(key), Some(sec)) = (cfg.aliexpress_app_key.clone(), cfg.aliexpress_app_secret.clone()) {
        let track_id = cfg
            .affiliate
            .aliexpress_tracking_id
            .clone()
            .unwrap_or_else(|| "default".to_string());
        active_providers.push(Box::new(AliExpressAffiliateProvider::new(
            client.clone(),
            key,
            sec,
            track_id,
        )));
    }

    if active_providers.is_empty() && cfg.use_demo_fallback {
        println!("No live Affiliate API keys configured in .env -> using built-in Nov 2026 research snapshot.");
        active_providers.push(Box::new(DemoSnapshotProvider));
    }

    let mut raw_offers = Vec::new();
    for provider in &active_providers {
        println!("Querying provider: {}...", provider.name());
        match provider.fetch_offers(&catalog).await {
            Ok(mut items) => {
                println!("  -> {} offers fetched", items.len());
                raw_offers.append(&mut items);
            }
            Err(err) => {
                eprintln!("  -> Provider {} error: {:#}", provider.name(), err);
            }
        }
    }

    let history_path = "data/price_history.jsonl";
    let stats_30d = load_30d_stats(history_path);
    let today_str = Utc::now().format("%Y-%m-%d").to_string();

    let mut enriched = Vec::new();
    let mut history_entries = Vec::new();

    for raw in raw_offers {
        let Some(spec) = catalog_map.get(&raw.part_number) else {
            continue;
        };

        let price_usd = fx.to_usd(raw.price_local, &raw.currency);
        let price_per_tb_usd = if spec.capacity_tb > 0.0 {
            price_usd / spec.capacity_tb
        } else {
            price_usd
        };

        let discount_pct = raw.list_price_local.and_then(|list_p| {
            if list_p > raw.price_local && list_p > 0.0 {
                Some(((list_p - raw.price_local) / list_p) * 100.0)
            } else {
                None
            }
        });

        let key = (raw.part_number.clone(), raw.region.clone(), raw.store_name.clone());
        let (avg_30d_usd, is_30d_low) = match stats_30d.get(&key) {
            Some(st) => (Some(st.avg_usd), price_usd <= st.min_usd + 0.01),
            None => (None, false),
        };

        let deal_badge = compute_deal_badge(discount_pct, is_30d_low, price_per_tb_usd);
        let affiliate_url = build_affiliate_url(&raw, &cfg.affiliate);

        history_entries.push(PriceHistoryEntry {
            date: today_str.clone(),
            part_number: raw.part_number.clone(),
            region: raw.region.clone(),
            store_name: raw.store_name.clone(),
            currency: raw.currency.clone(),
            price_local: raw.price_local,
            price_usd,
        });

        enriched.push(EnrichedOffer {
            part_number: spec.part_number.clone(),
            drive_type: spec.drive_type.clone(),
            brand: spec.brand.clone(),
            model: spec.model.clone(),
            capacity_tb: spec.capacity_tb,
            form_factor: spec.form_factor.clone(),
            recording_tech: spec.recording_tech.clone(),
            speed_spec: spec.speed_spec.clone(),
            warranty_years: spec.warranty_years,
            use_case: spec.use_case.clone(),
            highlight: spec.highlight.clone(),
            highlight_th: spec.highlight_th.clone(),
            provider: raw.provider,
            store_name: raw.store_name,
            region: raw.region,
            currency: raw.currency,
            price_local: raw.price_local,
            list_price_local: raw.list_price_local,
            discount_pct,
            price_usd,
            price_per_tb_usd,
            avg_30d_usd,
            is_30d_low,
            deal_badge,
            promo_label: raw.promo_label,
            in_stock: raw.in_stock,
            affiliate_url,
            fetched_at: raw.fetched_at,
        });
    }

    // Sort by best $/TB ascending so the highest-converting deals appear first
    enriched.sort_by(|a, b| {
        a.price_per_tb_usd
            .partial_cmp(&b.price_per_tb_usd)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    append_history(history_path, &history_entries)?;

    let daily_report = DailyReport {
        generated_at: Utc::now(),
        fx_source: fx.source,
        total_offers: enriched.len(),
        offers: enriched,
    };

    report::write_all_reports("output", &daily_report)?;

    // Auto-sync into parent Vue app's public/data/hdd-deals.json when present
    if std::path::Path::new("../public").is_dir() {
        let _ = std::fs::create_dir_all("../public/data");
        if std::fs::copy("output/daily_report.json", "../public/data/hdd-deals.json").is_ok() {
            println!("   - ../public/data/hdd-deals.json (Synced to Vue index page)");
        }
    }

    println!("\n✅ Daily run complete!");
    println!("   Total offers processed: {}", daily_report.total_offers);
    println!("   Generated outputs:");
    println!("   - output/index.html         (Interactive comparison page)");
    println!("   - output/comparison.md      (Markdown table)");
    println!("   - output/daily_report.json  (API / frontend payload)");
    println!("   - output/daily_report.csv   (Spreadsheet export)");
    println!("   - data/price_history.jsonl  (30-day history log)");

    Ok(())
}
