<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ArrowRight, ExternalLink, HardDrive } from '@lucide/vue'
import AppLink from '@/components/ui/AppLink.vue'
import { useLocale } from '@/composables/useLocale'
import { isValidStorageDealsReport } from '@/lib/storageDeals'
import { trackAffiliateClick } from '@/lib/analytics'
import type { StorageOffer } from '@/types/storageDeals'

const { locale } = useLocale()
const offers = ref<StorageOffer[]>([])
const loading = ref(true)
const failed = ref(false)

const copy = computed(() =>
  locale.value === 'th'
    ? {
        eyebrow: 'HDD DEALS',
        title: 'ดีล HDD แนะนำ 4 รายการ',
        subtitle: 'เลือกรุ่นที่มีสินค้า พร้อมเรียงตามราคาต่อ TB ที่คุ้มที่สุด',
        perTb: 'ต่อ TB',
        deal: 'ดูดีล',
        viewAll: 'ดูดีล HDD ทั้งหมด',
        loading: 'กำลังโหลดดีล HDD',
        error: 'โหลดดีล HDD ไม่สำเร็จ กรุณาลองใหม่อีกครั้ง',
        empty: 'ยังไม่มีดีล HDD ที่พร้อมจำหน่าย',
      }
    : {
        eyebrow: 'HDD DEALS',
        title: 'Top 4 HDD deals',
        subtitle: 'In-stock models ranked by the lowest price per TB.',
        perTb: 'per TB',
        deal: 'View deal',
        viewAll: 'View all HDD deals',
        loading: 'Loading HDD deals',
        error: 'Could not load HDD deals. Please try again.',
        empty: 'No in-stock HDD deals are available right now.',
      },
)

const topOffers = computed(() => {
  const sorted = offers.value
    .filter((offer) => offer.drive_type === 'Hdd' && offer.in_stock)
    .sort((a, b) => a.price_per_tb_usd - b.price_per_tb_usd)
  const seen = new Set<string>()

  return sorted.filter((offer) => {
    const modelKey = `${offer.brand}|${offer.model}|${offer.capacity_tb}`
    if (seen.has(modelKey) || seen.size >= 4) return false
    seen.add(modelKey)
    return true
  })
})

onMounted(async () => {
  try {
    const response = await fetch('/data/hdd-deals.json', { cache: 'no-store' })
    if (!response.ok) throw new Error(`HTTP ${response.status}`)
    const payload: unknown = await response.json()
    if (!isValidStorageDealsReport(payload)) throw new Error('Invalid storage deals report')
    offers.value = payload.offers
  } catch {
    failed.value = true
  } finally {
    loading.value = false
  }
})

function formatPrice(offer: StorageOffer): string {
  return new Intl.NumberFormat(locale.value === 'th' ? 'th-TH' : 'en-US', {
    style: 'currency',
    currency: offer.currency,
    maximumFractionDigits: offer.currency === 'THB' || offer.currency === 'JPY' ? 0 : 2,
  }).format(offer.price_local)
}

const flags: Record<string, string> = { US: '🇺🇸', TH: '🇹🇭', UK: '🇬🇧', DE: '🇩🇪', JP: '🇯🇵' }
</script>

<template>
  <section class="flex flex-col gap-5" aria-labelledby="home-hdd-deals-title">
    <header class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
      <div>
        <p class="text-xs font-semibold uppercase tracking-[0.2em] text-cyan-700 dark:text-cyan-300">{{ copy.eyebrow }}</p>
        <h2 id="home-hdd-deals-title" class="mt-1 flex items-center gap-2 text-2xl font-extrabold tracking-tight text-slate-900 dark:text-slate-100">
          <HardDrive :size="22" class="text-cyan-600 dark:text-cyan-400" />
          {{ copy.title }}
        </h2>
        <p class="mt-1.5 max-w-2xl text-sm text-slate-600 dark:text-slate-400">{{ copy.subtitle }}</p>
      </div>
      <AppLink
        to="/hdd"
        class="inline-flex shrink-0 items-center justify-center gap-2 rounded-xl bg-cyan-600 px-4 py-2.5 text-sm font-bold text-white shadow-sm transition hover:bg-cyan-500 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-cyan-500 focus-visible:ring-offset-2 dark:focus-visible:ring-offset-slate-950"
      >
        {{ copy.viewAll }}
        <ArrowRight :size="16" />
      </AppLink>
    </header>

    <div v-if="loading" class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4" aria-busy="true" :aria-label="copy.loading">
      <div v-for="index in 4" :key="index" class="h-48 animate-pulse rounded-3xl border border-slate-200 bg-slate-100 dark:border-slate-800 dark:bg-slate-900" />
    </div>
    <p v-else-if="failed" role="alert" class="rounded-2xl border border-rose-200 bg-rose-50 p-4 text-sm text-rose-700 dark:border-rose-900 dark:bg-rose-950/40 dark:text-rose-300">
      {{ copy.error }}
    </p>
    <p v-else-if="topOffers.length === 0" class="rounded-2xl border border-slate-200 bg-white p-4 text-sm text-slate-600 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300">
      {{ copy.empty }}
    </p>
    <div v-else class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      <article
        v-for="(offer, index) in topOffers"
        :key="`${offer.part_number}-${offer.region}-${offer.store_name}`"
        class="flex min-w-0 flex-col gap-4 rounded-3xl border border-slate-200/80 bg-white/90 p-5 shadow-[0_12px_36px_-24px_rgba(15,23,42,0.4)] dark:border-slate-800/80 dark:bg-slate-900/80"
      >
        <div class="flex items-center justify-between gap-3">
          <span class="text-xs font-bold tabular-nums text-cyan-700 dark:text-cyan-300">{{ String(index + 1).padStart(2, '0') }}</span>
          <span v-if="offer.recording_tech === 'CMR'" class="rounded-md border border-emerald-200 bg-emerald-50 px-2 py-0.5 text-[11px] font-bold text-emerald-700 dark:border-emerald-800 dark:bg-emerald-950/50 dark:text-emerald-300">CMR</span>
        </div>
        <div class="min-w-0">
          <h3 class="line-clamp-2 min-h-12 text-base font-bold text-slate-900 dark:text-slate-100">{{ offer.brand }} {{ offer.model }}</h3>
          <p class="mt-1 truncate text-xs text-slate-500 dark:text-slate-400">{{ flags[offer.region] }} {{ offer.store_name }} · {{ offer.capacity_tb }}TB</p>
        </div>
        <div class="mt-auto border-t border-slate-100 pt-3 dark:border-slate-800">
          <p class="text-lg font-extrabold tabular-nums text-slate-900 dark:text-white">{{ formatPrice(offer) }}</p>
          <p class="text-xs text-slate-500 dark:text-slate-400">${{ offer.price_per_tb_usd.toFixed(2) }} {{ copy.perTb }}</p>
        </div>
        <a
          :href="offer.affiliate_url"
          target="_blank"
          rel="nofollow sponsored noopener noreferrer"
          class="inline-flex items-center justify-center gap-1.5 rounded-xl border border-slate-200 px-3 py-2 text-sm font-semibold text-slate-700 transition hover:border-cyan-400 hover:text-cyan-700 dark:border-slate-700 dark:text-slate-200 dark:hover:text-cyan-300"
          @click="trackAffiliateClick(offer, 'home_top')"
        >
          {{ copy.deal }}
          <ExternalLink :size="14" />
        </a>
      </article>
    </div>
  </section>
</template>
