import type { StorageOffer } from '@/types/storageDeals'

declare global {
  interface Window {
    dataLayer?: unknown[]
    gtag?: (...args: unknown[]) => void
  }
}

export type AffiliatePlacement = 'spotlight' | 'list' | 'home_top'

const DEFAULT_ANALYTICS_ID = 'GTM-55HZXTRT'
const ANALYTICS_ID_PATTERN = /^(?:G|GTM)-[A-Z0-9]+$/i
let initialized = false

export function isValidGa4MeasurementId(id: string | undefined): id is string {
  return typeof id === 'string' && ANALYTICS_ID_PATTERN.test(id.trim())
}

function getAnalyticsId(): string | null {
  const raw = import.meta.env.VITE_GA4_MEASUREMENT_ID?.trim() || DEFAULT_ANALYTICS_ID
  return isValidGa4MeasurementId(raw) ? raw : null
}

function isLocalhost(): boolean {
  if (typeof window === 'undefined') return true
  const host = window.location.hostname
  return host === 'localhost' || host === '127.0.0.1' || host === '::1'
}

export function initAnalytics(): boolean {
  if (initialized || typeof window === 'undefined' || typeof document === 'undefined') return false
  if (isLocalhost()) return false

  const analyticsId = getAnalyticsId()
  if (!analyticsId) return false

  const isGtm = analyticsId.toUpperCase().startsWith('GTM-')

  window.dataLayer = window.dataLayer || []
  window.gtag = (...args: unknown[]) => {
    window.dataLayer?.push(args)
  }

  if (isGtm) {
    window.dataLayer.push({ 'gtm.start': Date.now(), event: 'gtm.js' })
  }
  window.gtag('js', new Date())
  if (!isGtm) {
    window.gtag('config', analyticsId, { send_page_view: false })
  }

  const script = document.createElement('script')
  script.async = true
  script.src = isGtm
    ? `https://www.googletagmanager.com/gtm.js?id=${encodeURIComponent(analyticsId)}`
    : `https://www.googletagmanager.com/gtag/js?id=${encodeURIComponent(analyticsId)}`
  document.head.appendChild(script)

  initialized = true
  return true
}

export function trackPageView(pagePath: string, pageTitle?: string): void {
  if (typeof window === 'undefined' || typeof window.gtag !== 'function') return
  window.gtag('event', 'page_view', {
    page_path: pagePath,
    page_title: pageTitle,
  })
}

export function trackAffiliateClick(offer: StorageOffer, placement: AffiliatePlacement): void {
  if (typeof window === 'undefined' || typeof window.gtag !== 'function') return
  window.gtag('event', 'affiliate_click', {
    part_number: offer.part_number,
    brand: offer.brand,
    model: offer.model,
    drive_type: offer.drive_type,
    capacity_tb: offer.capacity_tb,
    region: offer.region,
    store_name: offer.store_name,
    price_usd: offer.price_usd,
    price_per_tb_usd: offer.price_per_tb_usd,
    placement,
  })
}
