<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  AlertTriangle,
  Award,
  Building2,
  CheckCircle2,
  ExternalLink,
  Flame,
  Gamepad2,
  Globe,
  HardDrive,
  Laptop,
  RotateCcw,
  Search,
  Server,
  ShieldCheck,
  Sparkles,
  TrendingDown,
  X,
  Zap,
} from '@lucide/vue'
import type { DriveType, RegionCode, StorageDealsReport, StorageOffer, UseCase } from '@/types/storageDeals'

type Lang = 'th' | 'en'
type RegionFilter = 'ALL' | Exclude<RegionCode, 'GLOBAL'>
type TypeFilter = 'ALL' | 'Hdd' | 'NvmeSsd'
type UseCaseFilter = 'ALL' | UseCase
type SortBy = 'per_tb' | 'discount' | 'price_usd' | 'capacity'

const FLAGS: Record<string, string> = {
  US: '🇺🇸',
  TH: '🇹🇭',
  UK: '🇬🇧',
  DE: '🇩🇪',
  JP: '🇯🇵',
  GLOBAL: '🌐',
}

function detectGeo(): { region: RegionFilter; lang: Lang } {
  try {
    const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || ''
    const navLang = (navigator.language || '').toLowerCase()
    if (tz.includes('Bangkok') || navLang.startsWith('th')) return { region: 'TH', lang: 'th' }
    if (tz.includes('Tokyo') || navLang.startsWith('ja')) return { region: 'JP', lang: 'en' }
    if (tz.includes('London') || navLang === 'en-gb') return { region: 'UK', lang: 'en' }
    if (tz.includes('Berlin') || tz.includes('Vienna') || navLang.startsWith('de')) return { region: 'DE', lang: 'en' }
    if (tz.startsWith('America/')) return { region: 'US', lang: 'en' }
  } catch {
    // ignore
  }
  return { region: 'ALL', lang: 'en' }
}

const detected = detectGeo()
const lang = ref<Lang>(detected.lang)
const activeRegion = ref<RegionFilter>(detected.region)
const activeType = ref<TypeFilter>('ALL')
const activeUseCase = ref<UseCaseFilter>('ALL')
const cmrOnly = ref(false)
const search = ref('')
const sortBy = ref<SortBy>('per_tb')

const report = ref<StorageDealsReport | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)

onMounted(async () => {
  try {
    const res = await fetch('/data/hdd-deals.json', { cache: 'no-store' })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    report.value = (await res.json()) as StorageDealsReport
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Failed to load storage deals'
  } finally {
    loading.value = false
  }
})

const t = computed(() =>
  lang.value === 'th'
    ? {
        eyebrow: 'อัปเดตราคาทุกวัน · Worldwide Affiliate Tracker',
        title: 'เปรียบเทียบราคา HDD & NVMe SSD ทั่วโลก',
        subtitle: 'เทียบราคาต่อ TB ($/TB) ข้ามร้านดังในไทย, สหรัฐฯ, อังกฤษ, เยอรมนี และญี่ปุ่น พร้อมป้าย CMR แท้สำหรับ NAS',
        top3Title: 'ดีลเด่นแนะนำวันนี้',
        topBestTb: 'คุ้มสุดต่อ TB',
        topDiscount: 'ลดราคาแรงสุด',
        topPick: 'แนะนำ NAS / NVMe',
        storageLabel: 'ประเภท',
        regionLabel: 'ประเทศ',
        useCaseLabel: 'การใช้งาน',
        allStorage: 'ทั้งหมด',
        allRegions: 'ทุกประเทศ',
        allUseCase: 'ทั้งหมด',
        searchPh: 'ค้นหาแบรนด์, รุ่น, ความจุ หรือรหัสสินค้า (เช่น IronWolf, 990 PRO, 20TB)...',
        cmrOnly: 'เฉพาะ CMR (เหมาะใส่ NAS)',
        sortPerTb: 'เรียงตาม: ราคาต่อ TB ถูกสุด',
        sortDisc: 'เรียงตาม: ลดราคา % มากสุด',
        sortPrice: 'เรียงตาม: ราคาต่ำสุด (USD)',
        sortCap: 'เรียงตาม: ความจุมากสุด',
        cta: 'เช็คดีลที่ร้าน',
        perTbUnit: 'ต่อ TB (USD)',
        warranty: ' ปี ประกัน',
        showing: 'แสดง',
        offersText: 'รายการ',
        bestVal: 'คุ้มสุดตอนนี้',
        avg30d: 'เฉลี่ย 30 วัน',
        low30d: 'ต่ำสุดใน 30 วัน',
        updated: 'อัปเดตล่าสุด',
        showAllBtn: 'ดูทุกประเทศ',
        backLocalBtn: 'กลับไปประเทศของฉัน',
        resetFilters: 'ล้างตัวกรอง',
        noResults: 'ไม่พบสินค้าที่ตรงกับตัวกรอง',
        noResultsSub: 'ลองล้างคำค้นหา หรือกดเลือกดู "ทุกประเทศ"',
        disclosure:
          'Affiliate Disclosure: ลิงก์ร้านค้าในส่วนนี้เป็นลิงก์ Affiliate หากคุณสั่งซื้อผ่านลิงก์ เราอาจได้รับค่าคอมมิชชันโดยคุณไม่ต้องจ่ายเพิ่มใดๆ',
      }
    : {
        eyebrow: 'Updated Daily · Worldwide Affiliate Tracker',
        title: 'Worldwide HDD & NVMe SSD Deals',
        subtitle: 'Compare live $/TB across US, Thailand, UK, Germany & Japan with verified CMR & DRAM specs.',
        top3Title: 'Today’s Spotlight Deals',
        topBestTb: 'Best $/TB Value',
        topDiscount: 'Biggest Price Drop',
        topPick: 'Top NAS / NVMe Pick',
        storageLabel: 'Storage',
        regionLabel: 'Region',
        useCaseLabel: 'Use Case',
        allStorage: 'All',
        allRegions: 'All Regions',
        allUseCase: 'All',
        searchPh: 'Search brand, model, capacity, or part number (e.g. IronWolf, 990 PRO, 24TB)...',
        cmrOnly: 'CMR Only (NAS Safe)',
        sortPerTb: 'Sort: Best $/TB',
        sortDisc: 'Sort: Biggest Discount %',
        sortPrice: 'Sort: Lowest Price (USD)',
        sortCap: 'Sort: Largest Capacity',
        cta: 'Check Deal',
        perTbUnit: 'per TB (USD)',
        warranty: 'Y Warranty',
        showing: 'Showing',
        offersText: 'verified offers',
        bestVal: 'Best Value',
        avg30d: '30d avg',
        low30d: '30d Low',
        updated: 'Updated',
        showAllBtn: 'Show All Regions',
        backLocalBtn: 'Back to Local Region',
        resetFilters: 'Reset filters',
        noResults: 'No matching drives found',
        noResultsSub: 'Try clearing a filter or switching Region to All.',
        disclosure:
          'Affiliate Disclosure: As an Amazon Associate and affiliate partner, we may earn a commission from qualifying purchases at no extra cost to you.',
      },
)

const hasActiveFilters = computed(
  () =>
    activeType.value !== 'ALL' ||
    activeRegion.value !== 'ALL' ||
    activeUseCase.value !== 'ALL' ||
    cmrOnly.value ||
    search.value.trim().length > 0,
)

function resetAllFilters() {
  activeType.value = 'ALL'
  activeRegion.value = 'ALL'
  activeUseCase.value = 'ALL'
  cmrOnly.value = false
  search.value = ''
  sortBy.value = 'per_tb'
}

const filteredOffers = computed<StorageOffer[]>(() => {
  if (!report.value) return []
  const q = search.value.trim().toLowerCase()

  const list = report.value.offers.filter((o) => {
    if (activeType.value !== 'ALL' && o.drive_type !== activeType.value) return false
    if (activeRegion.value !== 'ALL' && o.region !== activeRegion.value) return false
    if (activeUseCase.value !== 'ALL' && o.use_case !== activeUseCase.value) return false
    if (cmrOnly.value && o.recording_tech !== 'CMR') return false
    if (q) {
      const hay = `${o.brand} ${o.model} ${o.part_number} ${o.store_name} ${o.capacity_tb}tb ${o.drive_type}`.toLowerCase()
      if (!hay.includes(q)) return false
    }
    return true
  })

  return [...list].sort((a, b) => {
    if (sortBy.value === 'discount') return (b.discount_pct ?? 0) - (a.discount_pct ?? 0)
    if (sortBy.value === 'price_usd') return a.price_usd - b.price_usd
    if (sortBy.value === 'capacity') return b.capacity_tb - a.capacity_tb
    return a.price_per_tb_usd - b.price_per_tb_usd
  })
})

const top3Picks = computed(() => {
  const list = filteredOffers.value
  if (!list.length) return []

  const offerId = (o: StorageOffer) => `${o.part_number}-${o.region}-${o.store_name}`
  const byPerTb = [...list].sort((a, b) => a.price_per_tb_usd - b.price_per_tb_usd)
  const bestTb = byPerTb[0]!

  const byDisc = [...list].sort((a, b) => (b.discount_pct ?? 0) - (a.discount_pct ?? 0))
  const bestDisc = byDisc.find((o) => offerId(o) !== offerId(bestTb)) ?? byDisc[0]!

  const nasOrNvme = list.filter((o) => o.use_case === 'Nas' || o.use_case === 'Enterprise' || o.drive_type === 'NvmeSsd')
  const pickPool = [...(nasOrNvme.length ? nasOrNvme : list)].sort((a, b) => a.price_per_tb_usd - b.price_per_tb_usd)
  const topPick =
    pickPool.find((o) => offerId(o) !== offerId(bestTb) && offerId(o) !== offerId(bestDisc)) ?? pickPool[0]!

  const picks = [
    { key: 'tb', variant: 'cyan', icon: Sparkles, label: t.value.topBestTb, offer: bestTb },
    { key: 'disc', variant: 'orange', icon: Flame, label: t.value.topDiscount, offer: bestDisc },
    { key: 'pick', variant: 'violet', icon: Award, label: t.value.topPick, offer: topPick },
  ]

  // Deduplicate if filtered list has fewer than 3 distinct offers
  const seen = new Set<string>()
  return picks.filter((p) => {
    const id = offerId(p.offer)
    if (seen.has(id)) return false
    seen.add(id)
    return true
  })
})

const updatedLabel = computed(() => {
  if (!report.value) return ''
  try {
    return new Date(report.value.generated_at).toLocaleDateString(lang.value === 'th' ? 'th-TH' : 'en-US', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
    })
  } catch {
    return report.value.generated_at.slice(0, 10)
  }
})

function fmtLocal(currency: string, val: number): string {
  if (currency === 'USD') return `$${val.toFixed(2)}`
  if (currency === 'THB') return `฿${Math.round(val).toLocaleString()}`
  if (currency === 'GBP') return `£${val.toFixed(2)}`
  if (currency === 'EUR') return `€${val.toFixed(2)}`
  if (currency === 'JPY') return `¥${Math.round(val).toLocaleString()}`
  return `${val.toFixed(2)} ${currency}`
}

function toggleGeoQuick() {
  activeRegion.value = activeRegion.value === 'ALL' ? detected.region : 'ALL'
}

const regionOptions: { value: RegionFilter; label: string }[] = [
  { value: 'US', label: '🇺🇸 US' },
  { value: 'TH', label: '🇹🇭 Thailand' },
  { value: 'UK', label: '🇬🇧 UK' },
  { value: 'DE', label: '🇩🇪 Germany' },
  { value: 'JP', label: '🇯🇵 Japan' },
]

const useCaseOptions: { value: UseCaseFilter; label: string; icon: typeof Server }[] = [
  { value: 'Nas', label: 'NAS / RAID', icon: Server },
  { value: 'Enterprise', label: 'Enterprise', icon: Building2 },
  { value: 'ExternalBackup', label: 'External', icon: HardDrive },
  { value: 'Portable', label: 'Portable', icon: Laptop },
  { value: 'GamingWorkstation', label: 'Gaming / Creator', icon: Gamepad2 },
]

function isNvme(dt: DriveType): boolean {
  return dt === 'NvmeSsd'
}
</script>

<template>
  <section class="flex flex-col gap-6">
    <!-- Section Header -->
    <div class="flex flex-wrap items-end justify-between gap-4">
      <div>
        <p class="text-xs font-semibold uppercase tracking-[0.2em] text-cyan-600 dark:text-cyan-400">
          {{ t.eyebrow }}
        </p>
        <h2 class="mt-1 text-2xl font-extrabold tracking-tight text-slate-900 dark:text-slate-100 sm:text-3xl">
          {{ t.title }}
        </h2>
        <p class="mt-1.5 max-w-2xl text-sm text-slate-600 dark:text-slate-400">
          {{ t.subtitle }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-3">
        <div
          role="group"
          aria-label="Language"
          class="inline-flex rounded-full border border-slate-200 bg-white p-1 shadow-sm dark:border-slate-800 dark:bg-slate-900"
        >
          <button
            type="button"
            class="cursor-pointer rounded-full px-3 py-1 text-xs font-bold transition"
            :aria-pressed="lang === 'th'"
            :class="
              lang === 'th'
                ? 'bg-cyan-600 text-white shadow-sm'
                : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100'
            "
            @click="lang = 'th'"
          >
            🇹🇭 ไทย
          </button>
          <button
            type="button"
            class="cursor-pointer rounded-full px-3 py-1 text-xs font-bold transition"
            :aria-pressed="lang === 'en'"
            :class="
              lang === 'en'
                ? 'bg-cyan-600 text-white shadow-sm'
                : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100'
            "
            @click="lang = 'en'"
          >
            🌐 EN
          </button>
        </div>

        <div v-if="report" class="text-right text-xs tabular-nums text-slate-500 dark:text-slate-400">
          <div>
            {{ t.updated }}: <strong class="text-slate-700 dark:text-slate-200">{{ updatedLabel }}</strong>
          </div>
          <div class="text-[11px]">FX: {{ report.fx_source }}</div>
        </div>
      </div>
    </div>

    <!-- Auto Geo Banner -->
    <div
      class="flex flex-wrap items-center justify-between gap-2 rounded-2xl border border-cyan-200/80 bg-cyan-50/70 px-4 py-2.5 text-xs text-slate-700 dark:border-cyan-900/70 dark:bg-cyan-950/40 dark:text-slate-200"
    >
      <div class="flex items-center gap-2">
        <Globe :size="15" class="shrink-0 text-cyan-600 dark:text-cyan-400" />
        <span v-if="activeRegion !== 'ALL'">
          <template v-if="lang === 'th'">
            แสดงดีลสำหรับประเทศ <strong>{{ FLAGS[activeRegion] }} {{ activeRegion }}</strong> ก่อน (ตรวจจับอัตโนมัติ)
          </template>
          <template v-else>
            Showing local deals for <strong>{{ FLAGS[activeRegion] }} {{ activeRegion }}</strong> first
          </template>
        </span>
        <span v-else>
          <template v-if="lang === 'th'">
            กำลังเปรียบเทียบราคา <strong>ทุกประเทศทั่วโลก</strong> (US, TH, UK, DE, JP)
          </template>
          <template v-else>
            Comparing prices across <strong>All Regions Worldwide</strong> (US, TH, UK, DE, JP)
          </template>
        </span>
      </div>

      <button
        v-if="activeRegion !== 'ALL' || detected.region !== 'ALL'"
        type="button"
        class="cursor-pointer rounded-full border border-cyan-300 bg-white px-3 py-1 text-xs font-semibold text-cyan-700 transition hover:bg-cyan-50 dark:border-cyan-800 dark:bg-slate-900 dark:text-cyan-300 dark:hover:bg-cyan-950"
        @click="toggleGeoQuick"
      >
        {{ activeRegion === 'ALL' ? `${t.backLocalBtn} (${detected.region})` : t.showAllBtn }}
      </button>
    </div>

    <!-- Loading Skeleton -->
    <div v-if="loading" class="flex flex-col gap-4" aria-busy="true" aria-label="Loading storage deals">
      <div class="grid gap-4 md:grid-cols-3">
        <div
          v-for="i in 3"
          :key="i"
          class="h-44 animate-pulse rounded-3xl border border-slate-200/80 bg-slate-100/80 dark:border-slate-800 dark:bg-slate-900/70"
        />
      </div>
      <div class="h-36 animate-pulse rounded-3xl border border-slate-200/80 bg-slate-100/80 dark:border-slate-800 dark:bg-slate-900/70" />
      <div
        v-for="i in 4"
        :key="i"
        class="h-24 animate-pulse rounded-2xl border border-slate-200/80 bg-slate-100/80 dark:border-slate-800 dark:bg-slate-900/70"
      />
    </div>

    <!-- Error -->
    <div
      v-else-if="error"
      class="rounded-3xl border border-rose-200 bg-rose-50 p-6 text-sm text-rose-700 dark:border-rose-900 dark:bg-rose-950/40 dark:text-rose-300"
    >
      {{ error }}
    </div>

    <template v-else>
      <!-- Top 3 Spotlight Cards -->
      <div v-if="top3Picks.length" class="flex flex-col gap-3">
        <h3 class="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-300">
          <Sparkles :size="14" class="text-cyan-600 dark:text-cyan-400" />
          {{ t.top3Title }}
        </h3>
        <div class="grid gap-4 md:grid-cols-3">
          <article
            v-for="pick in top3Picks"
            :key="pick.key"
            class="group relative flex flex-col justify-between gap-4 overflow-hidden rounded-3xl border bg-white/95 p-5 shadow-[0_12px_40px_-24px_rgba(15,23,42,0.35)] backdrop-blur transition hover:-translate-y-0.5 hover:shadow-[0_18px_46px_-26px_rgba(15,23,42,0.45)] dark:bg-slate-900/85"
            :class="
              pick.variant === 'cyan'
                ? 'border-cyan-200/90 dark:border-cyan-800/70'
                : pick.variant === 'orange'
                  ? 'border-orange-200/90 dark:border-orange-800/70'
                  : 'border-violet-200/90 dark:border-violet-800/70'
            "
          >
            <div>
              <div class="flex items-center justify-between gap-2">
                <span
                  class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-[11px] font-bold uppercase tracking-wide"
                  :class="
                    pick.variant === 'cyan'
                      ? 'bg-cyan-50 text-cyan-700 dark:bg-cyan-950/80 dark:text-cyan-300'
                      : pick.variant === 'orange'
                        ? 'bg-orange-50 text-orange-700 dark:bg-orange-950/80 dark:text-orange-300'
                        : 'bg-violet-50 text-violet-700 dark:bg-violet-950/80 dark:text-violet-300'
                  "
                >
                  <component :is="pick.icon" :size="12" />
                  {{ pick.label }}
                </span>

                <span
                  v-if="pick.offer.discount_pct"
                  class="rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-bold tabular-nums text-emerald-700 dark:bg-emerald-950/70 dark:text-emerald-300"
                >
                  -{{ pick.offer.discount_pct.toFixed(0) }}%
                </span>
              </div>

              <h4 class="mt-3 line-clamp-1 text-base font-bold text-slate-900 dark:text-slate-100">
                {{ pick.offer.brand }} {{ pick.offer.model }}
              </h4>
              <p class="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
                {{ FLAGS[pick.offer.region] }} {{ pick.offer.store_name }} · {{ pick.offer.capacity_tb }}TB
              </p>

              <div class="mt-4 flex items-baseline justify-between gap-2 border-t border-slate-100 pt-3 dark:border-slate-800">
                <div>
                  <span class="text-xl font-extrabold tabular-nums text-slate-900 dark:text-white">
                    {{ fmtLocal(pick.offer.currency, pick.offer.price_local) }}
                  </span>
                  <span
                    v-if="pick.offer.list_price_local"
                    class="ml-1.5 text-xs tabular-nums text-slate-400 line-through"
                  >
                    {{ fmtLocal(pick.offer.currency, pick.offer.list_price_local) }}
                  </span>
                </div>
                <span class="rounded-lg bg-slate-100 px-2 py-0.5 text-xs font-bold tabular-nums text-cyan-700 dark:bg-slate-800 dark:text-cyan-300">
                  ${{ pick.offer.price_per_tb_usd.toFixed(2) }}/TB
                </span>
              </div>
            </div>

            <a
              :href="pick.offer.affiliate_url"
              target="_blank"
              rel="nofollow sponsored noopener"
              class="inline-flex w-full items-center justify-center gap-1.5 rounded-xl bg-slate-900 px-4 py-2.5 text-sm font-semibold text-white shadow-sm transition hover:bg-slate-800 dark:bg-cyan-500 dark:text-slate-950 dark:hover:bg-cyan-400"
            >
              {{ t.cta }}
              <ExternalLink :size="14" />
            </a>
          </article>
        </div>
      </div>

      <!-- Filter Controls -->
      <div
        class="flex flex-col gap-3.5 rounded-3xl border border-slate-200/80 bg-white/90 p-5 shadow-[0_12px_40px_-24px_rgba(15,23,42,0.3)] backdrop-blur dark:border-slate-800/80 dark:bg-slate-900/80"
      >
        <!-- Search + CMR + Sort (Primary Controls First) -->
        <div class="flex flex-wrap items-center gap-3">
          <div class="relative min-w-[220px] flex-1">
            <Search :size="15" class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-400" />
            <input
              v-model="search"
              type="search"
              :aria-label="t.searchPh"
              :placeholder="t.searchPh"
              class="w-full rounded-xl border border-slate-200 bg-slate-50/80 py-2.5 pl-10 pr-9 text-sm text-slate-900 outline-none transition placeholder:text-slate-400 focus:border-cyan-500 focus:bg-white dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-100 dark:focus:bg-slate-800"
            />
            <button
              v-if="search"
              type="button"
              aria-label="Clear search"
              class="absolute right-2.5 top-1/2 -translate-y-1/2 cursor-pointer rounded-md p-1 text-slate-400 transition hover:bg-slate-200/70 hover:text-slate-700 dark:hover:bg-slate-700 dark:hover:text-slate-200"
              @click="search = ''"
            >
              <X :size="14" />
            </button>
          </div>

          <label
            class="inline-flex cursor-pointer select-none items-center gap-2 rounded-xl border px-3 py-2 text-xs font-semibold transition"
            :class="
              cmrOnly
                ? 'border-emerald-500/80 bg-emerald-50 text-emerald-800 dark:border-emerald-700 dark:bg-emerald-950/50 dark:text-emerald-300'
                : 'border-slate-200 bg-slate-50/80 text-slate-700 hover:border-slate-300 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200'
            "
          >
            <input v-model="cmrOnly" type="checkbox" class="h-3.5 w-3.5 rounded accent-emerald-600" />
            <ShieldCheck :size="15" class="text-emerald-600 dark:text-emerald-400" />
            {{ t.cmrOnly }}
          </label>

          <select
            v-model="sortBy"
            aria-label="Sort offers"
            class="cursor-pointer rounded-xl border border-slate-200 bg-slate-50/80 px-3 py-2 text-xs font-semibold text-slate-700 outline-none transition focus:border-cyan-500 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200"
          >
            <option value="per_tb">{{ t.sortPerTb }}</option>
            <option value="discount">{{ t.sortDisc }}</option>
            <option value="price_usd">{{ t.sortPrice }}</option>
            <option value="capacity">{{ t.sortCap }}</option>
          </select>
        </div>

        <div class="h-px bg-slate-100 dark:bg-slate-800" />

        <!-- Storage Type -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-16 shrink-0 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            {{ t.storageLabel }}
          </span>
          <button
            type="button"
            :aria-pressed="activeType === 'ALL'"
            class="cursor-pointer rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeType === 'ALL'
                ? 'border-cyan-600 bg-cyan-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'ALL'"
          >
            {{ t.allStorage }}
          </button>
          <button
            type="button"
            :aria-pressed="activeType === 'Hdd'"
            class="inline-flex cursor-pointer items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeType === 'Hdd'
                ? 'border-cyan-600 bg-cyan-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'Hdd'"
          >
            <HardDrive :size="13" /> HDD (4TB–24TB)
          </button>
          <button
            type="button"
            :aria-pressed="activeType === 'NvmeSsd'"
            class="inline-flex cursor-pointer items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeType === 'NvmeSsd'
                ? 'border-violet-600 bg-violet-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-violet-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'NvmeSsd'"
          >
            <Zap :size="13" /> NVMe SSD (PCIe 4.0)
          </button>
        </div>

        <!-- Region -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-16 shrink-0 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            {{ t.regionLabel }}
          </span>
          <button
            type="button"
            :aria-pressed="activeRegion === 'ALL'"
            class="cursor-pointer rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeRegion === 'ALL'
                ? 'border-cyan-600 bg-cyan-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeRegion = 'ALL'"
          >
            🌐 {{ t.allRegions }}
          </button>
          <button
            v-for="reg in regionOptions"
            :key="reg.value"
            type="button"
            :aria-pressed="activeRegion === reg.value"
            class="cursor-pointer rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeRegion === reg.value
                ? 'border-cyan-600 bg-cyan-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeRegion = reg.value"
          >
            {{ reg.label }}
          </button>
        </div>

        <!-- Use Case -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-16 shrink-0 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            {{ t.useCaseLabel }}
          </span>
          <button
            type="button"
            :aria-pressed="activeUseCase === 'ALL'"
            class="cursor-pointer rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeUseCase === 'ALL'
                ? 'border-cyan-600 bg-cyan-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeUseCase = 'ALL'"
          >
            {{ t.allUseCase }}
          </button>
          <button
            v-for="uc in useCaseOptions"
            :key="uc.value"
            type="button"
            :aria-pressed="activeUseCase === uc.value"
            class="inline-flex cursor-pointer items-center gap-1.5 rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeUseCase === uc.value
                ? 'border-cyan-600 bg-cyan-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeUseCase = uc.value"
          >
            <component :is="uc.icon" :size="12" />
            {{ uc.label }}
          </button>
        </div>
      </div>

      <!-- Summary Bar -->
      <div class="flex flex-wrap items-center justify-between gap-3 text-xs text-slate-500 dark:text-slate-400">
        <div class="flex flex-wrap items-center gap-4">
          <span>
            {{ t.showing }}
            <strong class="tabular-nums text-slate-900 dark:text-slate-100">{{ filteredOffers.length }}</strong>
            {{ t.offersText }}
          </span>
          <span v-if="filteredOffers[0]">
            {{ t.bestVal }}:
            <strong class="tabular-nums text-cyan-700 dark:text-cyan-400">
              ${{ filteredOffers[0].price_per_tb_usd.toFixed(2) }}/TB
            </strong>
            ({{ filteredOffers[0].brand }} {{ filteredOffers[0].model }})
          </span>
        </div>

        <button
          v-if="hasActiveFilters"
          type="button"
          class="inline-flex cursor-pointer items-center gap-1 rounded-full border border-slate-200 bg-white px-3 py-1 text-xs font-semibold text-slate-600 transition hover:border-slate-300 hover:text-slate-900 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-300 dark:hover:text-white"
          @click="resetAllFilters"
        >
          <RotateCcw :size="12" />
          {{ t.resetFilters }}
        </button>
      </div>

      <!-- Empty State -->
      <div
        v-if="!filteredOffers.length"
        class="flex flex-col items-center rounded-3xl border border-slate-200 bg-white p-10 text-center dark:border-slate-800 dark:bg-slate-900"
      >
        <p class="text-base font-bold text-slate-900 dark:text-slate-100">{{ t.noResults }}</p>
        <p class="mt-1 text-sm text-slate-500 dark:text-slate-400">{{ t.noResultsSub }}</p>
        <button
          v-if="hasActiveFilters"
          type="button"
          class="mt-4 inline-flex cursor-pointer items-center gap-1.5 rounded-xl bg-cyan-600 px-4 py-2 text-xs font-semibold text-white transition hover:bg-cyan-500"
          @click="resetAllFilters"
        >
          <RotateCcw :size="13" />
          {{ t.resetFilters }}
        </button>
      </div>

      <!-- Offers List -->
      <div v-else class="flex flex-col gap-3">
        <article
          v-for="offer in filteredOffers"
          :key="`${offer.part_number}-${offer.region}-${offer.store_name}`"
          class="grid items-center gap-4 rounded-2xl border border-slate-200/85 bg-white/95 p-4 shadow-sm transition hover:border-cyan-400/80 hover:shadow-md dark:border-slate-800/80 dark:bg-slate-900/85 md:grid-cols-[116px_1fr_164px_168px]"
        >
          <!-- $/TB + Mobile Price Header -->
          <div class="flex items-center justify-between gap-3 md:block">
            <div
              class="rounded-xl border px-3 py-2.5 text-center"
              :class="
                isNvme(offer.drive_type)
                  ? 'border-violet-200 bg-violet-50/80 dark:border-violet-800/70 dark:bg-violet-950/40'
                  : 'border-cyan-200 bg-cyan-50/80 dark:border-cyan-800/70 dark:bg-cyan-950/40'
              "
            >
              <div
                class="text-lg font-extrabold tabular-nums"
                :class="isNvme(offer.drive_type) ? 'text-violet-700 dark:text-violet-300' : 'text-cyan-700 dark:text-cyan-300'"
              >
                ${{ offer.price_per_tb_usd.toFixed(2) }}
              </div>
              <div class="text-[10px] font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                {{ t.perTbUnit }}
              </div>
            </div>

            <!-- Mobile-only price readout -->
            <div class="text-right md:hidden">
              <div class="text-lg font-extrabold tabular-nums text-slate-900 dark:text-white">
                {{ fmtLocal(offer.currency, offer.price_local) }}
              </div>
              <div v-if="offer.list_price_local" class="flex items-center justify-end gap-1.5 text-xs tabular-nums">
                <span class="text-slate-400 line-through">{{ fmtLocal(offer.currency, offer.list_price_local) }}</span>
                <span v-if="offer.discount_pct" class="font-bold text-emerald-600 dark:text-emerald-400">
                  -{{ offer.discount_pct.toFixed(0) }}%
                </span>
              </div>
            </div>
          </div>

          <!-- Specs & Badges -->
          <div class="min-w-0">
            <div class="flex flex-wrap items-baseline gap-2">
              <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100 sm:text-base">
                {{ offer.brand }} {{ offer.model }}
              </h3>
              <span class="font-mono text-xs text-slate-400">{{ offer.part_number }}</span>
            </div>

            <!-- Primary Specs Line (clean, scannable) -->
            <div class="mt-1.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-slate-600 dark:text-slate-300">
              <span class="inline-flex items-center gap-1 font-semibold">
                <Zap v-if="isNvme(offer.drive_type)" :size="12" class="text-violet-600 dark:text-violet-400" />
                <HardDrive v-else :size="12" class="text-cyan-600 dark:text-cyan-400" />
                {{ isNvme(offer.drive_type) ? 'NVMe' : 'HDD' }}
              </span>
              <span class="text-slate-300 dark:text-slate-700">•</span>
              <span class="font-bold tabular-nums text-slate-900 dark:text-slate-100">{{ offer.capacity_tb }}TB</span>
              <span class="text-slate-300 dark:text-slate-700">•</span>
              <span>{{ offer.speed_spec }}</span>
              <span class="text-slate-300 dark:text-slate-700">•</span>
              <span class="tabular-nums">{{ offer.warranty_years }}{{ t.warranty }}</span>
            </div>

            <!-- Semantic Signal Badges Only -->
            <div class="mt-2 flex flex-wrap items-center gap-1.5">
              <span
                v-if="offer.recording_tech === 'CMR'"
                class="inline-flex items-center gap-1 rounded-md border border-emerald-200 bg-emerald-50 px-2 py-0.5 text-[11px] font-bold text-emerald-700 dark:border-emerald-800/80 dark:bg-emerald-950/50 dark:text-emerald-300"
              >
                <CheckCircle2 :size="11" /> CMR
              </span>
              <span
                v-else-if="offer.recording_tech === 'SMR'"
                class="inline-flex items-center gap-1 rounded-md border border-amber-200 bg-amber-50 px-2 py-0.5 text-[11px] font-bold text-amber-700 dark:border-amber-800/80 dark:bg-amber-950/50 dark:text-amber-300"
              >
                <AlertTriangle :size="11" /> SMR
              </span>
              <span
                v-else-if="offer.recording_tech === 'TlcDram'"
                class="inline-flex items-center gap-1 rounded-md border border-violet-200 bg-violet-50 px-2 py-0.5 text-[11px] font-bold text-violet-700 dark:border-violet-800/80 dark:bg-violet-950/50 dark:text-violet-300"
              >
                <Zap :size="11" /> TLC + DRAM
              </span>
              <span
                v-if="offer.is_30d_low"
                class="inline-flex items-center gap-1 rounded-md border border-cyan-200 bg-cyan-50 px-2 py-0.5 text-[11px] font-bold text-cyan-700 dark:border-cyan-800/80 dark:bg-cyan-950/50 dark:text-cyan-300"
              >
                <TrendingDown :size="11" /> {{ t.low30d }}
              </span>
              <span
                v-if="offer.deal_badge"
                class="rounded-md border border-orange-200 bg-orange-50 px-2 py-0.5 text-[11px] font-bold text-orange-700 dark:border-orange-800/80 dark:bg-orange-950/50 dark:text-orange-300"
              >
                {{ offer.deal_badge }}
              </span>
              <span
                v-if="offer.promo_label"
                class="rounded-md border border-slate-200 bg-slate-50 px-2 py-0.5 text-[11px] font-medium text-slate-600 dark:border-slate-700 dark:bg-slate-800/60 dark:text-slate-300"
              >
                {{ offer.promo_label }}
              </span>
            </div>

            <p class="mt-1.5 text-xs text-slate-500 dark:text-slate-400">
              {{ lang === 'th' && offer.highlight_th ? offer.highlight_th : offer.highlight }}
            </p>
          </div>

          <!-- Local & USD Price (Desktop) -->
          <div class="hidden md:block md:text-right">
            <div class="text-lg font-extrabold tabular-nums text-slate-900 dark:text-white">
              {{ fmtLocal(offer.currency, offer.price_local) }}
            </div>
            <div v-if="offer.list_price_local" class="flex items-center justify-end gap-1.5 text-xs tabular-nums">
              <span class="text-slate-400 line-through">{{ fmtLocal(offer.currency, offer.list_price_local) }}</span>
              <span v-if="offer.discount_pct" class="font-bold text-emerald-600 dark:text-emerald-400">
                -{{ offer.discount_pct.toFixed(0) }}%
              </span>
            </div>
            <div class="text-[11px] tabular-nums text-slate-500 dark:text-slate-400">
              {{ offer.currency !== 'USD' ? `≈ $${offer.price_usd.toFixed(0)} USD` : 'Direct USD' }}
              <template v-if="offer.avg_30d_usd"> · {{ t.avg30d }} ${{ offer.avg_30d_usd.toFixed(0) }}</template>
            </div>
          </div>

          <!-- CTA -->
          <div>
            <a
              :href="offer.affiliate_url"
              target="_blank"
              rel="nofollow sponsored noopener"
              class="inline-flex w-full items-center justify-center gap-1.5 rounded-xl bg-emerald-600 px-4 py-2.5 text-sm font-bold text-white shadow-sm transition hover:bg-emerald-500"
            >
              {{ t.cta }}
              <ExternalLink :size="14" />
            </a>
            <div class="mt-1.5 text-center text-xs text-slate-500 dark:text-slate-400">
              {{ FLAGS[offer.region] }} {{ offer.store_name }}
            </div>
          </div>
        </article>
      </div>

      <!-- Affiliate Disclosure -->
      <p class="text-center text-xs text-slate-500 dark:text-slate-400">
        {{ t.disclosure }}
      </p>
    </template>
  </section>
</template>
