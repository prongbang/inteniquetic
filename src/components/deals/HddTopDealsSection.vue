<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ArrowRight, ExternalLink, HardDrive, Sparkles } from '@lucide/vue'
import AppLink from '@/components/ui/AppLink.vue'
import RecordingTechBadge from '@/components/deals/RecordingTechBadge.vue'
import { useLocale } from '@/composables/useLocale'
import { fetchStorageDealsReport } from '@/lib/storageDeals'
import { trackAffiliateClick } from '@/lib/analytics'
import type { StorageOffer } from '@/types/storageDeals'

const { locale } = useLocale()
const offers = ref<StorageOffer[]>([])
const generatedAt = ref<string>('')
const loading = ref(true)
const failed = ref(false)

const copy = computed(() =>
  locale.value === 'th'
    ? {
        eyebrow: 'HDD DEALS',
        title: 'ดีล HDD แนะนำ 4 รายการ',
        subtitle: 'เลือกรุ่นที่มีสินค้า พร้อมเรียงตามราคาต่อ TB ที่คุ้มที่สุด',
        bestValue: 'คุ้มที่สุด',
        dataAsOf: 'ข้อมูล ณ วันที่',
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
        bestValue: 'Best Value',
        dataAsOf: 'Data as of',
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
    const payload = await fetchStorageDealsReport()
    offers.value = payload.offers
    generatedAt.value = payload.generated_at
  } catch {
    failed.value = true
  } finally {
    loading.value = false
  }
})

const asOfLabel = computed(() => {
  if (!generatedAt.value) return ''
  try {
    return new Date(generatedAt.value).toLocaleDateString(locale.value === 'th' ? 'th-TH' : 'en-US', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
    })
  } catch {
    return generatedAt.value.slice(0, 10)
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
    <header class="flex flex-col gap-4 border-b border-slate-200/80 pb-5 sm:flex-row sm:items-end sm:justify-between dark:border-slate-800">
      <div>
        <p class="text-xs font-bold tracking-[0.2em] text-indigo-600 dark:text-indigo-400">{{ copy.eyebrow }}</p>
        <h2 id="home-hdd-deals-title" class="mt-2 flex items-center gap-2 text-2xl font-semibold tracking-tight text-slate-900 dark:text-slate-100">
          <HardDrive :size="21" class="text-indigo-600 dark:text-indigo-400" />
          {{ copy.title }}
        </h2>
        <p class="mt-1.5 max-w-2xl text-sm text-slate-600 dark:text-slate-400">
          {{ copy.subtitle }}
          <span v-if="asOfLabel" class="ml-1.5 inline-flex items-center rounded-full border border-slate-200/90 bg-slate-100/80 px-2.5 py-0.5 text-xs font-medium tabular-nums text-slate-600 dark:border-slate-700/80 dark:bg-slate-800/80 dark:text-slate-300">
            {{ copy.dataAsOf }} {{ asOfLabel }}
          </span>
        </p>
      </div>
      <AppLink
        to="/hdd"
        class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-xl border border-indigo-200/90 bg-indigo-50/80 px-4 text-sm font-semibold text-indigo-700 transition-all hover:-translate-y-0.5 hover:border-indigo-300 hover:bg-indigo-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#4f46e5] focus-visible:ring-offset-2 dark:border-indigo-500/30 dark:bg-indigo-500/15 dark:text-indigo-300 dark:hover:bg-indigo-500/25 dark:focus-visible:ring-offset-[#090d16]"
      >
        {{ copy.viewAll }}
        <ArrowRight :size="16" />
      </AppLink>
    </header>

    <div v-if="loading" class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4" aria-busy="true" :aria-label="copy.loading">
      <div v-for="index in 4" :key="index" class="h-52 animate-pulse rounded-2xl border border-slate-200 bg-slate-100 dark:border-slate-800 dark:bg-slate-900" />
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
        :class="[
          'group flex min-w-0 flex-col gap-4 rounded-2xl border p-5 shadow-xs transition-all duration-200 hover:-translate-y-0.5 hover:shadow-lg',
          index === 0
            ? 'border-indigo-300/90 bg-gradient-to-b from-amber-50/45 via-white to-white ring-1 ring-indigo-500/20 hover:border-indigo-400 dark:border-indigo-500/50 dark:from-indigo-950/35 dark:via-slate-900 dark:to-slate-900 dark:ring-indigo-400/20'
            : 'border-slate-200/90 bg-white hover:border-indigo-300 dark:border-slate-800 dark:bg-slate-900 dark:hover:border-indigo-500/50',
        ]"
      >
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-1.5">
            <span
              :class="[
                'inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-bold tabular-nums',
                index === 0
                  ? 'bg-indigo-600 text-white shadow-2xs dark:bg-indigo-500'
                  : 'bg-slate-100 text-slate-700 dark:bg-slate-800 dark:text-slate-300',
              ]"
            >
              #{{ String(index + 1).padStart(2, '0') }}
            </span>
            <span
              v-if="index === 0"
              class="inline-flex items-center gap-1 rounded-full border border-amber-300/80 bg-amber-50 px-2 py-0.5 text-[11px] font-bold text-amber-800 dark:border-amber-400/30 dark:bg-amber-500/15 dark:text-amber-300"
            >
              <Sparkles :size="11" />
              {{ copy.bestValue }}
            </span>
          </div>
          <RecordingTechBadge :tech="offer.recording_tech" align="right" />
        </div>

        <div class="min-w-0">
          <h3 class="text-base font-semibold leading-6 text-slate-900 transition-colors group-hover:text-indigo-700 dark:text-slate-100 dark:group-hover:text-indigo-300">
            {{ offer.brand }} {{ offer.model }}
          </h3>
          <p class="mt-1 flex flex-wrap gap-x-1.5 text-xs leading-5 text-slate-500 dark:text-slate-400">
            <span class="font-semibold tabular-nums text-slate-700 dark:text-slate-300">{{ offer.capacity_tb }}TB</span>
            <span aria-hidden="true">·</span>
            <span>{{ flags[offer.region] }} {{ offer.store_name }}</span>
          </p>
        </div>

        <div class="mt-auto flex items-baseline justify-between gap-2 border-t border-slate-100 pt-3.5 dark:border-slate-800">
          <p class="text-xl font-extrabold tabular-nums text-slate-950 dark:text-white">{{ formatPrice(offer) }}</p>
          <span class="rounded-lg border border-emerald-200/80 bg-emerald-50 px-2.5 py-0.5 text-xs font-bold tabular-nums text-[#059669] dark:border-emerald-500/25 dark:bg-emerald-500/15 dark:text-emerald-300">
            ${{ offer.price_per_tb_usd.toFixed(2) }} {{ copy.perTb }}
          </span>
        </div>

        <a
          :href="offer.affiliate_url"
          target="_blank"
          rel="nofollow sponsored noopener noreferrer"
          class="inline-flex min-h-11 items-center justify-center gap-1.5 rounded-xl bg-orange-600 px-3 text-sm font-semibold text-white shadow-sm shadow-orange-600/20 transition-all hover:bg-orange-700 hover:shadow-md focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#4f46e5] focus-visible:ring-offset-2 dark:bg-orange-600 dark:hover:bg-orange-500 dark:focus-visible:ring-offset-slate-900"
          @click="trackAffiliateClick(offer, 'home_top')"
        >
          {{ copy.deal }}
          <ExternalLink :size="14" />
        </a>
      </article>
    </div>
  </section>
</template>
