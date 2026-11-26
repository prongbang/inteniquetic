use crate::tracker::models::{HddCatalogItem, RawOffer, Region};
use crate::tracker::providers::PriceProvider;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;

/// Official Amazon Creators API provider (OAuth 2.0, replaces retired PA-API v5).
/// Supports multi-region marketplaces (US, UK, DE, JP).
pub struct AmazonCreatorsProvider {
    client: Client,
    client_id: String,
    client_secret: String,
    marketplaces: Vec<Region>,
    partner_tags: HashMap<Region, String>,
}

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
}

impl AmazonCreatorsProvider {
    pub fn new(
        client: Client,
        client_id: String,
        client_secret: String,
        marketplaces: Vec<Region>,
        partner_tags: HashMap<Region, String>,
    ) -> Self {
        Self {
            client,
            client_id,
            client_secret,
            marketplaces,
            partner_tags,
        }
    }

    fn endpoint_for(region: &Region) -> Option<(&'static str, &'static str, &'static str)> {
        match region {
            Region::US => Some(("https://creatorsapi.amazon.com/catalog/v1/searchItems", "www.amazon.com", "USD")),
            Region::UK => Some(("https://creatorsapi.amazon.co.uk/catalog/v1/searchItems", "www.amazon.co.uk", "GBP")),
            Region::DE => Some(("https://creatorsapi.amazon.de/catalog/v1/searchItems", "www.amazon.de", "EUR")),
            Region::JP => Some(("https://creatorsapi.amazon.co.jp/catalog/v1/searchItems", "www.amazon.co.jp", "JPY")),
            _ => None,
        }
    }

    async fn fetch_oauth_token(&self) -> Result<String> {
        let resp = self
            .client
            .post("https://api.amazon.com/auth/o2/token")
            .form(&[
                ("grant_type", "client_credentials"),
                ("client_id", self.client_id.as_str()),
                ("client_secret", self.client_secret.as_str()),
                ("scope", "creatorsapi::default"),
            ])
            .send()
            .await?;

        if !resp.status().is_success() {
            return Err(anyhow!("Amazon OAuth failed with status {}", resp.status()));
        }
        let parsed: OAuthTokenResponse = resp.json().await?;
        Ok(parsed.access_token)
    }
}

#[async_trait]
impl PriceProvider for AmazonCreatorsProvider {
    fn name(&self) -> &'static str {
        "amazon-creators-api"
    }

    async fn fetch_offers(&self, catalog: &[HddCatalogItem]) -> Result<Vec<RawOffer>> {
        let token = self.fetch_oauth_token().await?;
        let mut results = Vec::new();

        for region in &self.marketplaces {
            let Some((endpoint, marketplace, default_currency)) = Self::endpoint_for(region) else {
                continue;
            };
            let partner_tag = self
                .partner_tags
                .get(region)
                .cloned()
                .unwrap_or_else(|| "default-20".to_string());

            for item in catalog {
                // Amazon Creators API uses lowerCamelCase parameters
                let body = json!({
                    "keywords": item.part_number,
                    "searchIndex": "Electronics",
                    "itemCount": 1,
                    "partnerTag": partner_tag,
                    "partnerType": "Associates",
                    "marketplace": marketplace,
                    "resources": [
                        "offersV2.listings.price",
                        "offersV2.listings.savingBasis",
                        "offersV2.listings.availability"
                    ]
                });

                let resp = self
                    .client
                    .post(endpoint)
                    .bearer_auth(&token)
                    .json(&body)
                    .send()
                    .await;

                if let Ok(r) = resp {
                    if let Ok(val) = r.json::<serde_json::Value>().await {
                        if let Some(first) = val
                            .pointer("/searchResult/items/0")
                        {
                            let price = first
                                .pointer("/offersV2/listings/0/price/money/amount")
                                .and_then(|v| v.as_f64());
                            let list_price = first
                                .pointer("/offersV2/listings/0/savingBasis/money/amount")
                                .and_then(|v| v.as_f64());
                            let currency = first
                                .pointer("/offersV2/listings/0/price/money/currency")
                                .and_then(|v| v.as_str())
                                .unwrap_or(default_currency)
                                .to_string();
                            let detail_url = first
                                .get("detailPageURL")
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string();

                            if let Some(price_local) = price {
                                results.push(RawOffer {
                                    part_number: item.part_number.clone(),
                                    provider: self.name().to_string(),
                                    store_name: format!("Amazon {}", region.as_str()),
                                    region: region.clone(),
                                    currency,
                                    price_local,
                                    list_price_local: list_price,
                                    promo_label: None,
                                    in_stock: true,
                                    product_url: detail_url.clone(),
                                    prebuilt_affiliate_url: Some(detail_url),
                                    fetched_at: Utc::now(),
                                });
                            }
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}
