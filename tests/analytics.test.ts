import { describe, expect, test } from 'bun:test'
import { isValidGa4MeasurementId, trackAffiliateClick, trackPageView } from '../src/lib/analytics'
import type { StorageOffer } from '../src/types/storageDeals'

describe('GA4 analytics helper', () => {
  test('validates GA4 and GTM measurement ID formats', () => {
    expect(isValidGa4MeasurementId('G-ABC123XYZ')).toBe(true)
    expect(isValidGa4MeasurementId('GTM-55HZXTRT')).toBe(true)
    expect(isValidGa4MeasurementId(' G-1A2B3C4D ')).toBe(true)
    expect(isValidGa4MeasurementId('')).toBe(false)
    expect(isValidGa4MeasurementId(undefined)).toBe(false)
    expect(isValidGa4MeasurementId('UA-12345-1')).toBe(false)
  })

  test('is a safe no-op when gtag is unavailable', () => {
    const sampleOffer: StorageOffer = {
      part_number: 'ST8000VN004',
      drive_type: 'Hdd',
      brand: 'Seagate',
      model: 'IronWolf 8TB',
      capacity_tb: 8,
      form_factor: '3.5"',
      recording_tech: 'CMR',
      speed_spec: '7200 RPM',
      warranty_years: 3,
      use_case: 'Nas',
      highlight: 'NAS CMR drive',
      highlight_th: 'ฮาร์ดดิสก์ NAS CMR',
      provider: 'Demo',
      store_name: 'Shopee TH',
      region: 'TH',
      currency: 'THB',
      price_local: 9490,
      list_price_local: 10900,
      discount_pct: 13,
      price_usd: 279.68,
      price_per_tb_usd: 34.96,
      avg_30d_usd: null,
      is_30d_low: false,
      deal_badge: null,
      promo_label: null,
      in_stock: true,
      affiliate_url: 'https://example.com/deal',
      fetched_at: '2026-11-25T00:00:00Z',
    }

    expect(() => trackPageView('/hdd', 'HDD & SSD Deals')).not.toThrow()
    expect(() => trackAffiliateClick(sampleOffer, 'list')).not.toThrow()
  })
})
