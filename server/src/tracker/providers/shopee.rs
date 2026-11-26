use crate::tracker::models::{HddCatalogItem, RawOffer, Region};
use crate::tracker::providers::PriceProvider;
use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use serde_json::json;
use sha2::{Digest, Sha256};

/// Official Shopee Affiliate Open API (GraphQL + SHA256 signed request).
/// Docs: https://affiliate.shopee.co.th -> Open API section.
pub struct ShopeeAffiliateProvider {
    client: Client,
    app_id: String,
    app_secret: String,
    region: Region,
}

impl ShopeeAffiliateProvider {
    pub fn new(client: Client, app_id: String, app_secret: String, region: Region) -> Self {
        Self {
            client,
            app_id,
            app_secret,
            region,
        }
    }

    fn endpoint(&self) -> (&'static str, &'static str) {
        match self.region {
            Region::TH => ("https://open-api.affiliate.shopee.co.th/graphql", "THB"),
            _ => ("https://open-api.affiliate.shopee.sg/graphql", "SGD"),
        }
    }

    fn sign_header(&self, timestamp: i64, payload: &str) -> String {
        // Signature = SHA256(appId + timestamp + payload + secret)
        let raw = format!("{}{}{}{}", self.app_id, timestamp, payload, self.app_secret);
        let mut hasher = Sha256::new();
        hasher.update(raw.as_bytes());
        let sig = hex::encode(hasher.finalize());
        format!(
            "SHA256 Credential={}, Timestamp={}, Signature={}",
            self.app_id, timestamp, sig
        )
    }
}

#[async_trait]
impl PriceProvider for ShopeeAffiliateProvider {
    fn name(&self) -> &'static str {
        "shopee-affiliate-open-api"
    }

    async fn fetch_offers(&self, catalog: &[HddCatalogItem]) -> Result<Vec<RawOffer>> {
        let (endpoint, currency) = self.endpoint();
        let mut offers = Vec::new();

        for item in catalog {
            let query = r#"
                query ProductSearch($keyword: String!) {
                    productOfferV2(keyword: $keyword, sortType: 2, page: 1, limit: 1) {
                        nodes {
                            productName
                            priceMin
                            priceMax
                            offerLink
                            productLink
                            shopName
                            commissionRate
                        }
                    }
                }
            "#;

            let body = json!({
                "query": query,
                "variables": { "keyword": item.part_number }
            });
            let payload = serde_json::to_string(&body)?;
            let ts = Utc::now().timestamp();
            let auth = self.sign_header(ts, &payload);

            let resp = self
                .client
                .post(endpoint)
                .header("Authorization", auth)
                .header("Content-Type", "application/json")
                .body(payload)
                .send()
                .await;

            if let Ok(r) = resp {
                if let Ok(val) = r.json::<serde_json::Value>().await {
                    if let Some(node) = val.pointer("/data/productOfferV2/nodes/0") {
                        let price_local = node
                            .get("priceMin")
                            .and_then(|v| v.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| v.as_f64()));
                        let offer_link = node
                            .get("offerLink")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        let product_link = node
                            .get("productLink")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();

                        if let Some(price) = price_local {
                            offers.push(RawOffer {
                                part_number: item.part_number.clone(),
                                provider: self.name().to_string(),
                                store_name: format!("Shopee {}", self.region.as_str()),
                                region: self.region.clone(),
                                currency: currency.to_string(),
                                price_local: price,
                                list_price_local: None,
                                promo_label: Some("Shopee Affiliate Deal".to_string()),
                                in_stock: true,
                                product_url: product_link,
                                prebuilt_affiliate_url: offer_link,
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
