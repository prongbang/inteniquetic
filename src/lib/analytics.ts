import type { StorageOffer } from '@/types/storageDeals'

declare global {
  interface Window {
    dataLayer?: unknown[]
    gtag?: (...args: unknown[]) => void
  }
}

export type AffiliatePlacement = 'spotlight' | 'list' | 'home_top'

const GA4_ID_PATTERN = /^G-[A-Z0-9]+$/i
let initialized = false

export function isValidGa4MeasurementId(id: string | undefined): id is string {
  return typeof id === 'string' && GA4_ID_PATTERN.test(id.trim())
}

function getMeasurementId(): string | null {
  const raw = import.meta.env.VITE_GA4_MEASUREMENT_ID?.trim()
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

  const measurementId = getMeasurementId()
  if (!measurementId) return false

  window.dataLayer = window.dataLayer || []
  window.gtag = (...args: unknown[]) => {
    window.dataLayer?.push(args)
  }

  window.gtag('js', new Date())
  window.gtag('config', measurementId, { send_page_view: false })

  const script = document.createElement('script')
  script.async = true
  script.src = `https://www.googletagmanager.com/gtag/js?id=${encodeURIComponent(measurementId)}`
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
