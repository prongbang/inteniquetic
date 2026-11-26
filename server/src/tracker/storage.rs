use crate::tracker::models::{PriceHistoryEntry, Region};
use anyhow::Result;
use chrono::{Duration, NaiveDate, Utc};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

pub type HistoryKey = (String, Region, String);

#[derive(Debug, Default)]
pub struct PriceStats30d {
    pub avg_usd: f64,
    pub min_usd: f64,
}

/// Loads up to the last 30 days of price history from a JSONL file.
pub fn load_30d_stats<P: AsRef<Path>>(path: P) -> HashMap<HistoryKey, PriceStats30d> {
    let mut grouped: HashMap<HistoryKey, Vec<f64>> = HashMap::new();
    let cutoff = (Utc::now() - Duration::days(30)).date_naive();

    let Ok(file) = fs::File::open(path) else {
        return HashMap::new();
    };

    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(entry) = serde_json::from_str::<PriceHistoryEntry>(trimmed) {
            if let Ok(d) = NaiveDate::parse_from_str(&entry.date, "%Y-%m-%d") {
                if d >= cutoff {
                    let key = (entry.part_number, entry.region, entry.store_name);
                    grouped.entry(key).or_default().push(entry.price_usd);
                }
            }
        }
    }

    let mut stats = HashMap::new();
    for (k, prices) in grouped {
        if !prices.is_empty() {
            let sum: f64 = prices.iter().sum();
            let avg = sum / prices.len() as f64;
            let min = prices.iter().copied().fold(f64::INFINITY, f64::min);
            stats.insert(k, PriceStats30d { avg_usd: avg, min_usd: min });
        }
    }
    stats
}

/// Appends today's price entries to the JSONL history log.
pub fn append_history<P: AsRef<Path>>(path: P, entries: &[PriceHistoryEntry]) -> Result<()> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    for entry in entries {
        let line = serde_json::to_string(entry)?;
        writeln!(file, "{}", line)?;
    }
    Ok(())
}
