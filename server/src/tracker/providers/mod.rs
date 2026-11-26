pub mod aliexpress;
pub mod amazon;
pub mod demo;
pub mod lazada;
pub mod shopee;

use crate::tracker::models::{HddCatalogItem, RawOffer};
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait PriceProvider: Send + Sync {
    fn name(&self) -> &'static str;
    async fn fetch_offers(&self, catalog: &[HddCatalogItem]) -> Result<Vec<RawOffer>>;
}
