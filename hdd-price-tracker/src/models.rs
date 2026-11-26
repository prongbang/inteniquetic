use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DriveType {
    Hdd,
    NvmeSsd,
    SataSsd,
}

impl fmt::Display for DriveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DriveType::Hdd => write!(f, "HDD"),
            DriveType::NvmeSsd => write!(f, "NVMe SSD"),
            DriveType::SataSsd => write!(f, "SATA SSD"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RecordingTech {
    CMR,
    SMR,
    TlcDram,
    TlcDramless,
    Unknown,
}

impl fmt::Display for RecordingTech {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordingTech::CMR => write!(f, "CMR"),
            RecordingTech::SMR => write!(f, "SMR"),
            RecordingTech::TlcDram => write!(f, "TLC + DRAM"),
            RecordingTech::TlcDramless => write!(f, "TLC"),
            RecordingTech::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UseCase {
    Nas,
    Enterprise,
    ExternalBackup,
    Portable,
    GamingWorkstation,
}

impl fmt::Display for UseCase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UseCase::Nas => write!(f, "NAS / RAID"),
            UseCase::Enterprise => write!(f, "Enterprise / Server"),
            UseCase::ExternalBackup => write!(f, "External Backup"),
            UseCase::Portable => write!(f, "Portable"),
            UseCase::GamingWorkstation => write!(f, "Gaming / Creator"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Region {
    US,
    TH,
    UK,
    DE,
    JP,
    GLOBAL,
}

impl Region {
    pub fn as_str(&self) -> &'static str {
        match self {
            Region::US => "US",
            Region::TH => "TH",
            Region::UK => "UK",
            Region::DE => "DE",
            Region::JP => "JP",
            Region::GLOBAL => "GLOBAL",
        }
    }

    pub fn flag(&self) -> &'static str {
        match self {
            Region::US => "🇺🇸",
            Region::TH => "🇹🇭",
            Region::UK => "🇬🇧",
            Region::DE => "🇩🇪",
            Region::JP => "🇯🇵",
            Region::GLOBAL => "🌐",
        }
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HddCatalogItem {
    pub part_number: String,
    pub drive_type: DriveType,
    pub brand: String,
    pub model: String,
    pub capacity_tb: f64,
    pub form_factor: String,
    pub recording_tech: RecordingTech,
    pub speed_spec: String,
    pub warranty_years: u8,
    pub use_case: UseCase,
    pub search_keywords: String,
    pub highlight: String,
    pub highlight_th: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawOffer {
    pub part_number: String,
    pub provider: String,
    pub store_name: String,
    pub region: Region,
    pub currency: String,
    pub price_local: f64,
    pub list_price_local: Option<f64>,
    pub promo_label: Option<String>,
    pub in_stock: bool,
    pub product_url: String,
    /// If the Official Affiliate API already returned a ready-to-use short/tracking link
    pub prebuilt_affiliate_url: Option<String>,
    pub fetched_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichedOffer {
    pub part_number: String,
    pub drive_type: DriveType,
    pub brand: String,
    pub model: String,
    pub capacity_tb: f64,
    pub form_factor: String,
    pub recording_tech: RecordingTech,
    pub speed_spec: String,
    pub warranty_years: u8,
    pub use_case: UseCase,
    pub highlight: String,
    pub highlight_th: String,
    pub provider: String,
    pub store_name: String,
    pub region: Region,
    pub currency: String,
    pub price_local: f64,
    pub list_price_local: Option<f64>,
    pub discount_pct: Option<f64>,
    pub price_usd: f64,
    pub price_per_tb_usd: f64,
    pub avg_30d_usd: Option<f64>,
    pub is_30d_low: bool,
    pub deal_badge: Option<String>,
    pub promo_label: Option<String>,
    pub in_stock: bool,
    pub affiliate_url: String,
    pub fetched_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceHistoryEntry {
    pub date: String,
    pub part_number: String,
    pub region: Region,
    pub store_name: String,
    pub currency: String,
    pub price_local: f64,
    pub price_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyReport {
    pub generated_at: DateTime<Utc>,
    pub fx_source: String,
    pub total_offers: usize,
    pub offers: Vec<EnrichedOffer>,
}
