import type { StorageDealsReport } from '@/types/storageDeals'

const driveTypes = ['Hdd', 'NvmeSsd', 'SataSsd']
const recordingTechs = ['CMR', 'SMR', 'TlcDram', 'TlcDramless', 'Unknown']
const useCases = ['Nas', 'Enterprise', 'ExternalBackup', 'Portable', 'GamingWorkstation']
const regions = ['US', 'TH', 'UK', 'DE', 'JP', 'GLOBAL']

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isString(value: unknown): value is string {
  return typeof value === 'string'
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value)
}

function isNullableString(value: unknown): value is string | null {
  return value === null || isString(value)
}

function isNullableNumber(value: unknown): value is number | null {
  return value === null || isFiniteNumber(value)
}

function isHttpsUrl(value: unknown): value is string {
  if (!isString(value)) return false

  try {
    const url = new URL(value)
    return url.protocol === 'https:' && url.hostname.length > 0 && url.username === '' && url.password === ''
  } catch {
    return false
  }
}

function isStorageOffer(value: unknown): boolean {
  if (!isRecord(value)) return false

  return (
    isString(value.part_number) &&
    driveTypes.includes(value.drive_type as string) &&
    isString(value.brand) &&
    isString(value.model) &&
    isFiniteNumber(value.capacity_tb) &&
    isString(value.form_factor) &&
    recordingTechs.includes(value.recording_tech as string) &&
    isString(value.speed_spec) &&
    isFiniteNumber(value.warranty_years) &&
    useCases.includes(value.use_case as string) &&
    isString(value.highlight) &&
    (value.highlight_th === undefined || isNullableString(value.highlight_th)) &&
    isString(value.provider) &&
    isString(value.store_name) &&
    regions.includes(value.region as string) &&
    isString(value.currency) &&
    isFiniteNumber(value.price_local) &&
    isNullableNumber(value.list_price_local) &&
    isNullableNumber(value.discount_pct) &&
    isFiniteNumber(value.price_usd) &&
    isFiniteNumber(value.price_per_tb_usd) &&
    isNullableNumber(value.avg_30d_usd) &&
    typeof value.is_30d_low === 'boolean' &&
    isNullableString(value.deal_badge) &&
    isNullableString(value.promo_label) &&
    typeof value.in_stock === 'boolean' &&
    isHttpsUrl(value.affiliate_url) &&
    isString(value.fetched_at)
  )
}

export async function fetchStorageDealsReport(): Promise<StorageDealsReport> {
  const res = await fetch('/api/hdd-deals', { cache: 'no-store' })
  if (!res.ok) throw new Error(`HTTP ${res.status}`)
  const payload: unknown = await res.json()
  if (!isValidStorageDealsReport(payload)) throw new Error('Invalid storage deals report')
  return payload
}

export function isValidStorageDealsReport(value: unknown): value is StorageDealsReport {
  return (
    isRecord(value) &&
    isString(value.generated_at) &&
    isString(value.fx_source) &&
    Number.isInteger(value.total_offers) &&
    isFiniteNumber(value.total_offers) &&
    value.total_offers >= 0 &&
    Array.isArray(value.offers) &&
    value.offers.every(isStorageOffer)
  )
}
