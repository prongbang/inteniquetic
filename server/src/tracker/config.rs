use crate::tracker::models::{HddCatalogItem, Region};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct AffiliateConfig {
    pub amazon_tags: HashMap<Region, String>,
    pub shopee_affiliate_id: Option<String>,
    pub lazada_affiliate_id: Option<String>,
    pub aliexpress_tracking_id: Option<String>,
    pub impact_partner_id: Option<String>,
    pub sub_id_prefix: String,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub use_demo_fallback: bool,
    pub affiliate: AffiliateConfig,
    pub amazon_client_id: Option<String>,
    pub amazon_client_secret: Option<String>,
    pub amazon_marketplaces: Vec<Region>,
    pub shopee_app_id: Option<String>,
    pub shopee_app_secret: Option<String>,
    pub shopee_region: Region,
    pub lazada_app_key: Option<String>,
    pub lazada_app_secret: Option<String>,
    pub lazada_region: Region,
    pub aliexpress_app_key: Option<String>,
    pub aliexpress_app_secret: Option<String>,
}

fn non_empty_env(key: &str) -> Option<String> {
    env::var(key).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn parse_region(s: &str) -> Option<Region> {
    match s.trim().to_uppercase().as_str() {
        "US" => Some(Region::US),
        "TH" => Some(Region::TH),
        "UK" | "GB" => Some(Region::UK),
        "DE" | "EU" => Some(Region::DE),
        "JP" => Some(Region::JP),
        "GLOBAL" => Some(Region::GLOBAL),
        _ => None,
    }
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let mut amazon_tags = HashMap::new();
        if let Some(tag) = non_empty_env("AMAZON_TAG_US") {
            amazon_tags.insert(Region::US, tag);
        }
        if let Some(tag) = non_empty_env("AMAZON_TAG_UK") {
            amazon_tags.insert(Region::UK, tag);
        }
        if let Some(tag) = non_empty_env("AMAZON_TAG_DE") {
            amazon_tags.insert(Region::DE, tag);
        }
        if let Some(tag) = non_empty_env("AMAZON_TAG_JP") {
            amazon_tags.insert(Region::JP, tag);
        }

        let amazon_marketplaces = non_empty_env("AMAZON_MARKETPLACES")
            .unwrap_or_else(|| "US,UK,DE,JP".to_string())
            .split(',')
            .filter_map(parse_region)
            .collect();

        let use_demo_fallback = non_empty_env("USE_DEMO_FALLBACK")
            .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
            .unwrap_or(true);

        Self {
            use_demo_fallback,
            affiliate: AffiliateConfig {
                amazon_tags,
                shopee_affiliate_id: non_empty_env("SHOPEE_AFFILIATE_ID"),
                lazada_affiliate_id: non_empty_env("LAZADA_AFFILIATE_ID"),
                aliexpress_tracking_id: non_empty_env("ALIEXPRESS_TRACKING_ID"),
                impact_partner_id: non_empty_env("IMPACT_MEDIA_PARTNER_ID"),
                sub_id_prefix: non_empty_env("SUB_ID_PREFIX")
                    .unwrap_or_else(|| "hddtracker".to_string()),
            },
            amazon_client_id: non_empty_env("AMAZON_CLIENT_ID"),
            amazon_client_secret: non_empty_env("AMAZON_CLIENT_SECRET"),
            amazon_marketplaces,
            shopee_app_id: non_empty_env("SHOPEE_APP_ID"),
            shopee_app_secret: non_empty_env("SHOPEE_APP_SECRET"),
            shopee_region: non_empty_env("SHOPEE_REGION")
                .and_then(|s| parse_region(&s))
                .unwrap_or(Region::TH),
            lazada_app_key: non_empty_env("LAZADA_APP_KEY"),
            lazada_app_secret: non_empty_env("LAZADA_APP_SECRET"),
            lazada_region: non_empty_env("LAZADA_REGION")
                .and_then(|s| parse_region(&s))
                .unwrap_or(Region::TH),
            aliexpress_app_key: non_empty_env("ALIEXPRESS_APP_KEY"),
            aliexpress_app_secret: non_empty_env("ALIEXPRESS_APP_SECRET"),
        }
    }
}

pub fn load_catalog<P: AsRef<Path>>(path: P) -> Result<Vec<HddCatalogItem>> {
    let raw = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read catalog at {}", path.as_ref().display()))?;
    let items: Vec<HddCatalogItem> =
        serde_json::from_str(&raw).context("Failed to parse catalog.json")?;
    Ok(items)
}
