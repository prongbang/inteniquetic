import { describe, expect, test } from 'bun:test'
import { isValidStorageDealsReport } from '../src/lib/storageDeals'
import type { StorageDealsReport } from '../src/types/storageDeals'

function report(affiliateUrl = 'https://store.example/product'): StorageDealsReport {
  return {
    generated_at: '2026-11-27T08:00:00Z',
    fx_source: 'frankfurter.app',
    total_offers: 1,
    offers: [
      {
        part_number: 'WD-1',
        drive_type: 'Hdd',
        brand: 'Western Digital',
        model: 'Portable 5TB',
        capacity_tb: 5,
        form_factor: 'Portable',
        recording_tech: 'SMR',
        speed_spec: '5400 RPM',
        warranty_years: 2,
        use_case: 'Portable',
        highlight: 'Portable drive',
        highlight_th: 'ฮาร์ดไดรฟ์พกพา',
        provider: 'test',
        store_name: 'Store',
        region: 'TH',
        currency: 'THB',
        price_local: 1000,
        list_price_local: 1200,
        discount_pct: 16.6,
        price_usd: 30,
        price_per_tb_usd: 6,
        avg_30d_usd: null,
        is_30d_low: false,
        deal_badge: null,
        promo_label: null,
        in_stock: true,
        affiliate_url: affiliateUrl,
        fetched_at: '2026-11-27T08:00:00Z',
      },
    ],
  }
}

describe('storage deals report validation', () => {
  test('accepts a well-formed report with secure offer links', () => {
    expect(isValidStorageDealsReport(report())).toBe(true)
  })

  test('rejects offer URLs that do not use HTTPS', () => {
    expect(isValidStorageDealsReport(report('javascript:alert(1)'))).toBe(false)
  })

  test('rejects malformed report shapes', () => {
    expect(isValidStorageDealsReport({ generated_at: 42, offers: [] })).toBe(false)
  })

  test('accepts offers without Thai highlights so the UI can use English copy', () => {
    const value = report()
    delete value.offers[0]!.highlight_th
    expect(isValidStorageDealsReport(value)).toBe(true)
  })

  test('accepts null or empty Thai highlights so the UI can use English copy', () => {
    const value = report()
    value.offers[0]!.highlight_th = null
    expect(isValidStorageDealsReport(value)).toBe(true)
    value.offers[0]!.highlight_th = ''
    expect(isValidStorageDealsReport(value)).toBe(true)
  })
})
