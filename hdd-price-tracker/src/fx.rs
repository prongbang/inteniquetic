use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct FxRates {
    /// Units of currency per 1 USD (e.g., THB -> 34.8)
    pub per_usd: HashMap<String, f64>,
    pub source: String,
}

#[derive(Debug, Deserialize)]
struct FrankfurterResponse {
    rates: HashMap<String, f64>,
}

impl FxRates {
    pub fn fallback() -> Self {
        let mut per_usd = HashMap::new();
        per_usd.insert("USD".to_string(), 1.0);
        per_usd.insert("THB".to_string(), 34.80);
        per_usd.insert("GBP".to_string(), 0.79);
        per_usd.insert("EUR".to_string(), 0.95);
        per_usd.insert("JPY".to_string(), 153.0);
        per_usd.insert("SGD".to_string(), 1.34);
        Self {
            per_usd,
            source: "fallback-static-rates".to_string(),
        }
    }

    /// Fetches daily FX rates from the free Frankfurter API (ECB reference rates).
    /// Gracefully falls back to static rates if offline or unreachable.
    pub async fn fetch_live(client: &Client) -> Self {
        let url = "https://api.frankfurter.app/latest?from=USD&to=THB,GBP,EUR,JPY,SGD";
        let resp = client
            .get(url)
            .timeout(Duration::from_secs(6))
            .send()
            .await;

        match resp {
            Ok(r) if r.status().is_success() => match r.json::<FrankfurterResponse>().await {
                Ok(parsed) => {
                    let mut per_usd = parsed.rates;
                    per_usd.insert("USD".to_string(), 1.0);
                    Self {
                        per_usd,
                        source: "frankfurter.app (live)".to_string(),
                    }
                }
                Err(_) => Self::fallback(),
            },
            _ => Self::fallback(),
        }
    }

    pub fn to_usd(&self, amount: f64, currency: &str) -> f64 {
        let code = currency.to_uppercase();
        if code == "USD" {
            return amount;
        }
        match self.per_usd.get(&code) {
            Some(rate) if *rate > 0.0 => amount / rate,
            _ => amount,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_currency_conversion() {
        let fx = FxRates::fallback();
        let usd = fx.to_usd(3480.0, "THB");
        assert!((usd - 100.0).abs() < 0.01);
        assert!((fx.to_usd(250.0, "USD") - 250.0).abs() < 0.01);
    }
}
