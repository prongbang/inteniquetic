use crate::tracker::config::AffiliateConfig;
use crate::tracker::models::RawOffer;
use chrono::Utc;
use url::Url;

/// Builds an outbound affiliate URL for a given offer.
/// Priority:
/// 1. Official API prebuilt tracking/short link (if returned by Shopee/Lazada/AliExpress API)
/// 2. Domain-specific affiliate query parameter injection (Amazon Associates, Impact, etc.)
/// 3. Clean fallback product URL with UTM attribution
pub fn build_affiliate_url(offer: &RawOffer, cfg: &AffiliateConfig) -> String {
    if let Some(prebuilt) = &offer.prebuilt_affiliate_url {
        if !prebuilt.trim().is_empty() {
            return prebuilt.clone();
        }
    }

    let date_tag = Utc::now().format("%Y%m%d").to_string();
    let sub_id = format!("{}-{}-{}", cfg.sub_id_prefix, offer.region.as_str().to_lowercase(), date_tag);

    let Ok(mut parsed) = Url::parse(&offer.product_url) else {
        return offer.product_url.clone();
    };

    let host = parsed.host_str().unwrap_or_default().to_lowercase();

    if host.contains("amazon.") {
        if let Some(tag) = cfg.amazon_tags.get(&offer.region) {
            parsed.query_pairs_mut().append_pair("tag", tag);
            return parsed.to_string();
        }
    }

    if host.contains("shopee.") {
        if let Some(aff_id) = &cfg.shopee_affiliate_id {
            parsed
                .query_pairs_mut()
                .append_pair("aff_id", aff_id)
                .append_pair("sub_id", &sub_id);
            return parsed.to_string();
        }
    }

    if host.contains("lazada.") {
        if let Some(aff_id) = &cfg.lazada_affiliate_id {
            parsed
                .query_pairs_mut()
                .append_pair("laz_trackid", aff_id)
                .append_pair("sub_id", &sub_id);
            return parsed.to_string();
        }
    }

    if host.contains("aliexpress.") {
        if let Some(track_id) = &cfg.aliexpress_tracking_id {
            parsed
                .query_pairs_mut()
                .append_pair("aff_platform", "portals-tool")
                .append_pair("sk", track_id)
                .append_pair("aff_trace_key", &sub_id);
            return parsed.to_string();
        }
    }

    if host.contains("newegg.") || host.contains("bhphotovideo.") || host.contains("walmart.") || host.contains("seagate.") {
        if let Some(impact_id) = &cfg.impact_partner_id {
            parsed
                .query_pairs_mut()
                .append_pair("irclickid", impact_id)
                .append_pair("subId1", &sub_id);
            return parsed.to_string();
        }
    }

    // Default attribution parameters when no network ID is configured yet
    parsed
        .query_pairs_mut()
        .append_pair("utm_source", &cfg.sub_id_prefix)
        .append_pair("utm_medium", "affiliate")
        .append_pair("utm_campaign", &sub_id);

    parsed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracker::models::Region;
    use std::collections::HashMap;

    #[test]
    fn test_amazon_tag_injection() {
        let mut tags = HashMap::new();
        tags.insert(Region::US, "mytag-20".to_string());
        let cfg = AffiliateConfig {
            amazon_tags: tags,
            shopee_affiliate_id: None,
            lazada_affiliate_id: None,
            aliexpress_tracking_id: None,
            impact_partner_id: None,
            sub_id_prefix: "hddtracker".to_string(),
        };

        let offer = RawOffer {
            part_number: "WDBWLG0200HBK".to_string(),
            provider: "demo".to_string(),
            store_name: "Amazon US".to_string(),
            region: Region::US,
            currency: "USD".to_string(),
            price_local: 549.99,
            list_price_local: Some(879.99),
            promo_label: Some("Black Friday".to_string()),
            in_stock: true,
            product_url: "https://www.amazon.com/dp/B09VCXWPQG".to_string(),
            prebuilt_affiliate_url: None,
            fetched_at: Utc::now(),
        };

        let url = build_affiliate_url(&offer, &cfg);
        assert!(url.contains("tag=mytag-20"));
    }
}
