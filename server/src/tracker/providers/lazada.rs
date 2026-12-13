use crate::tracker::models::{HddCatalogItem, RawOffer, Region};
use crate::tracker::providers::PriceProvider;
use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde::Deserialize;
use sha2::Sha256;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Debug, Deserialize)]
struct SyncedLazadaOffer {
    part_number: String,
    price_thb: f64,
    product_url: String,
    affiliate_url: String,
}

type HmacSha256 = Hmac<Sha256>;

/// Official Lazada Affiliate Open Platform provider (HMAC-SHA256 signed).
pub struct LazadaAffiliateProvider {
    client: Client,
    app_key: String,
    app_secret: String,
    region: Region,
}

impl LazadaAffiliateProvider {
    pub fn new(client: Client, app_key: String, app_secret: String, region: Region) -> Self {
        Self {
            client,
            app_key,
            app_secret,
            region,
        }
    }

    fn base_url(&self) -> (&'static str, &'static str) {
        match self.region {
            Region::TH => ("https://api.lazada.co.th/rest", "THB"),
            _ => ("https://api.lazada.sg/rest", "SGD"),
        }
    }

    fn sign(&self, api_path: &str, params: &BTreeMap<String, String>) -> Result<String> {
        let mut concat = String::from(api_path);
        for (k, v) in params {
            concat.push_str(k);
            concat.push_str(v);
        }
        let mut mac = HmacSha256::new_from_slice(self.app_secret.as_bytes())?;
        mac.update(concat.as_bytes());
        Ok(hex::encode(mac.finalize().into_bytes()).to_uppercase())
    }
}

#[async_trait]
impl PriceProvider for LazadaAffiliateProvider {
    fn name(&self) -> &'static str {
        "lazada-affiliate-api"
    }

    async fn fetch_offers(&self, catalog: &[HddCatalogItem]) -> Result<Vec<RawOffer>> {
        // Prefer locally synced Playwright offers when available (bypasses Open Platform API requirement).
        let sync_paths = ["data/lazada_offers.json", "server/data/lazada_offers.json"];
        if let Some(raw_json) = sync_paths
            .iter()
            .find(|p| Path::new(p).exists())
            .and_then(|p| std::fs::read_to_string(p).ok())
        {
            if let Ok(synced) = serde_json::from_str::<Vec<SyncedLazadaOffer>>(&raw_json) {
                let by_part: HashMap<String, SyncedLazadaOffer> = synced
                    .into_iter()
                    .map(|o| (o.part_number.clone(), o))
                    .collect();

                let mut offers = Vec::new();
                for item in catalog {
                    if let Some(entry) = by_part.get(&item.part_number) {
                        offers.push(RawOffer {
                            part_number: item.part_number.clone(),
                            provider: "lazada-playwright-sync".to_string(),
                            store_name: "Lazada TH".to_string(),
                            region: Region::TH,
                            currency: "THB".to_string(),
                            price_local: entry.price_thb,
                            list_price_local: None,
                            promo_label: Some("Lazada Affiliate Deal".to_string()),
                            in_stock: true,
                            product_url: entry.product_url.clone(),
                            prebuilt_affiliate_url: Some(entry.affiliate_url.clone()),
                            fetched_at: Utc::now(),
                        });
                    }
                }
                return Ok(offers);
            }
        }

        let (base_url, currency) = self.base_url();
        let api_path = "/marketing/product/feed";
        let mut offers = Vec::new();

        for item in catalog {
            let mut params = BTreeMap::new();
            params.insert("app_key".to_string(), self.app_key.clone());
            params.insert("sign_method".to_string(), "sha256".to_string());
            params.insert("timestamp".to_string(), Utc::now().timestamp_millis().to_string());
            params.insert("offerType".to_string(), "1".to_string());
            params.insert("keywords".to_string(), item.part_number.clone());
            params.insert("limit".to_string(), "1".to_string());

            let sign = self.sign(api_path, &params)?;
            params.insert("sign".to_string(), sign);

            let url = format!("{}{}", base_url, api_path);
            let resp = self.client.get(&url).query(&params).send().await;

            if let Ok(r) = resp {
                if let Ok(val) = r.json::<serde_json::Value>().await {
                    if let Some(prod) = val.pointer("/result/data/0") {
                        let price_local = prod.get("discountPrice").and_then(|v| v.as_f64());
                        let list_price = prod.get("originalPrice").and_then(|v| v.as_f64());
                        let tracking_url = prod
                            .get("trackingLink")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        let product_url = prod
                            .get("productUrl")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();

                        if let Some(price) = price_local {
                            offers.push(RawOffer {
                                part_number: item.part_number.clone(),
                                provider: self.name().to_string(),
                                store_name: format!("Lazada {}", self.region.as_str()),
                                region: self.region.clone(),
                                currency: currency.to_string(),
                                price_local: price,
                                list_price_local: list_price,
                                promo_label: Some("Lazada Affiliate".to_string()),
                                in_stock: true,
                                product_url,
                                prebuilt_affiliate_url: tracking_url,
                                fetched_at: Utc::now(),
                            });
                        }
                    }
                }
            }
        }

        Ok(offers)
    }
}
