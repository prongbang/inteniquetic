export type DriveType = 'Hdd' | 'NvmeSsd' | 'SataSsd'
export type RecordingTech = 'CMR' | 'SMR' | 'TlcDram' | 'TlcDramless' | 'Unknown'
export type UseCase = 'Nas' | 'Enterprise' | 'ExternalBackup' | 'Portable' | 'GamingWorkstation'
export type RegionCode = 'US' | 'TH' | 'UK' | 'DE' | 'JP' | 'GLOBAL'

export interface StorageOffer {
  part_number: string
  drive_type: DriveType
  brand: string
  model: string
  capacity_tb: number
  form_factor: string
  recording_tech: RecordingTech
  speed_spec: string
  warranty_years: number
  use_case: UseCase
  highlight: string
  highlight_th?: string | null
  provider: string
  store_name: string
  region: RegionCode
  currency: string
  price_local: number
  list_price_local: number | null
  discount_pct: number | null
  price_usd: number
  price_per_tb_usd: number
  avg_30d_usd: number | null
  is_30d_low: boolean
  deal_badge: string | null
  promo_label: string | null
  in_stock: boolean
  affiliate_url: string
  fetched_at: string
}

export interface StorageDealsReport {
  generated_at: string
  fx_source: string
  total_offers: number
  offers: StorageOffer[]
}
