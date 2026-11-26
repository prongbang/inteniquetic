use crate::tracker::models::{HddCatalogItem, RawOffer, Region};
use crate::tracker::providers::PriceProvider;
use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::Client;
use sha2::Sha256;
use std::collections::BTreeMap;

type HmacSha256 = Hmac<Sha256>;

/// Official AliExpress Affiliate Open Platform provider (Worldwide 200+ countries).
pub struct AliExpressAffiliateProvider {
    client: Client,
    app_key: String,
    app_secret: String,
    tracking_id: String,
}

impl AliExpressAffiliateProvider {
    pub fn new(
        client: Client,
        app_key: String,
        app_secret: String,
        tracking_id: String,
    ) -> Self {
        Self {
            client,
            app_key,
            app_secret,
            tracking_id,
        }
    }

    fn sign(&self, params: &BTreeMap<String, String>) -> Result<String> {
        let mut concat = String::new();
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
impl PriceProvider for AliExpressAffiliateProvider {
    fn name(&self) -> &'static str {
        "aliexpress-affiliate-api"
    }

    async fn fetch_offers(&self, catalog: &[HddCatalogItem]) -> Result<Vec<RawOffer>> {
        let endpoint = "https://api-sg.aliexpress.com/sync";
        let mut offers = Vec::new();

        for item in catalog {
            let mut params = BTreeMap::new();
            params.insert("app_key".to_string(), self.app_key.clone());
            params.insert("method".to_string(), "aliexpress.affiliate.product.query".to_string());
            params.insert("sign_method".to_string(), "sha256".to_string());
            params.insert("timestamp".to_string(), Utc::now().timestamp_millis().to_string());
            params.insert("keywords".to_string(), item.part_number.clone());
            params.insert("target_currency".to_string(), "USD".to_string());
            params.insert("target_language".to_string(), "EN".to_string());
            params.insert("tracking_id".to_string(), self.tracking_id.clone());
            params.insert("page_size".to_string(), "1".to_string());

            let sign = self.sign(&params)?;
            params.insert("sign".to_string(), sign);

            let resp = self.client.get(endpoint).query(&params).send().await;

            if let Ok(r) = resp {
                if let Ok(val) = r.json::<serde_json::Value>().await {
                    if let Some(prod) = val.pointer(
                        "/aliexpress_affiliate_product_query_response/resp_result/result/products/product/0",
                    ) {
                        let price_local = prod
                            .get("target_sale_price")
                            .and_then(|v| v.as_str().and_then(|s| s.parse::<f64>().ok()));
                        let list_price = prod
                            .get("target_original_price")
                            .and_then(|v| v.as_str().and_then(|s| s.parse::<f64>().ok()));
                        let promo_link = prod
                            .get("promotion_link")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        let detail_url = prod
                            .get("product_detail_url")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();

                        if let Some(price) = price_local {
                            offers.push(RawOffer {
                                part_number: item.part_number.clone(),
                                provider: self.name().to_string(),
                                store_name: "AliExpress Global".to_string(),
                                region: Region::GLOBAL,
                                currency: "USD".to_string(),
                                price_local: price,
                                list_price_local: list_price,
                                promo_label: Some("Worldwide Shipping".to_string()),
                                in_stock: true,
                                product_url: detail_url,
                                prebuilt_affiliate_url: promo_link,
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
