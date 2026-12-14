<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  Award,
  Building2,
  ExternalLink,
  Flame,
  Gamepad2,
  Globe,
  HardDrive,
  Info,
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
import RecordingTechBadge from '@/components/deals/RecordingTechBadge.vue'
import type { DriveType, RegionCode, StorageDealsReport, StorageOffer, UseCase } from '@/types/storageDeals'
import { useLocale } from '@/composables/useLocale'
import { fetchStorageDealsReport } from '@/lib/storageDeals'
import { trackAffiliateClick } from '@/lib/analytics'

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

function detectGeo(): RegionFilter {
  try {
    const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || ''
    const navLang = (navigator.language || '').toLowerCase()
    if (tz.includes('Bangkok') || navLang.startsWith('th')) return 'TH'
    if (tz.includes('Tokyo') || navLang.startsWith('ja')) return 'JP'
    if (tz.includes('London') || navLang === 'en-gb') return 'UK'
    if (tz.includes('Berlin') || tz.includes('Vienna') || navLang.startsWith('de')) return 'DE'
    if (tz.startsWith('America/')) return 'US'
  } catch {
    // ignore
  }
  return 'ALL'
}

const detectedRegion = detectGeo()
const { locale } = useLocale()
const activeRegion = ref<RegionFilter>(detectedRegion)
const activeType = ref<TypeFilter>('ALL')
const activeUseCase = ref<UseCaseFilter>('ALL')
const cmrOnly = ref(false)
const search = ref('')
const sortBy = ref<SortBy>('per_tb')

const report = ref<StorageDealsReport | null>(null)
const loading = ref(true)
const error = ref(false)

onMounted(async () => {
  try {
    report.value = await fetchStorageDealsReport()
  } catch {
    error.value = true
  } finally {
    loading.value = false
  }
})

const t = computed(() =>
  locale.value === 'th'
    ? {
        eyebrow: 'อัปเดตราคาทุกวัน · Worldwide Price Tracker',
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
        cmrHint: 'CMR เขียนข้อมูลไม่ซ้อนแทร็ก ความเร็วเสถียร เหมาะกับ NAS/RAID ส่วน SMR ซ้อนแทร็กเพื่อความจุสูงแต่เขียนต่อเนื่องช้ากว่า',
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
        language: 'ภาษา',
        localDeals: 'แสดงดีลสำหรับประเทศ',
        autoDetected: 'ตรวจจับอัตโนมัติ',
        allWorldwide: 'ทุกประเทศทั่วโลก',
        loading: 'กำลังโหลดดีลพื้นที่จัดเก็บ',
        loadError: 'โหลดข้อมูลดีลไม่สำเร็จ กรุณาลองใหม่อีกครั้ง',
        clearSearch: 'ล้างคำค้นหา',
        sortOffers: 'เรียงลำดับดีล',
        directUsd: 'ราคา USD โดยตรง',
        regions: { US: 'สหรัฐฯ', TH: 'ไทย', UK: 'สหราชอาณาจักร', DE: 'เยอรมนี', JP: 'ญี่ปุ่น' },
        useCases: { Nas: 'NAS / RAID', Enterprise: 'องค์กร', ExternalBackup: 'External', Portable: 'พกพา', GamingWorkstation: 'เกม / Creator' },
      }
    : {
        eyebrow: 'Updated Daily · Worldwide Price Tracker',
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
        cmrHint: 'CMR uses non-overlapping tracks for steady writes (best for NAS/RAID); SMR overlaps tracks for higher capacity but slower sustained writes.',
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
        language: 'Language',
        localDeals: 'Showing local deals for',
        autoDetected: 'detected automatically',
        allWorldwide: 'All Regions Worldwide',
        loading: 'Loading storage deals',
        loadError: 'Could not load storage deals. Please try again.',
        clearSearch: 'Clear search',
        sortOffers: 'Sort offers',
        directUsd: 'Direct USD',
        regions: { US: 'US', TH: 'Thailand', UK: 'UK', DE: 'Germany', JP: 'Japan' },
        useCases: { Nas: 'NAS / RAID', Enterprise: 'Enterprise', ExternalBackup: 'External', Portable: 'Portable', GamingWorkstation: 'Gaming / Creator' },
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
    { key: 'tb', icon: Sparkles, label: t.value.topBestTb, offer: bestTb },
    { key: 'disc', icon: Flame, label: t.value.topDiscount, offer: bestDisc },
    { key: 'pick', icon: Award, label: t.value.topPick, offer: topPick },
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
    return new Date(report.value.generated_at).toLocaleDateString(locale.value === 'th' ? 'th-TH' : 'en-US', {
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
  activeRegion.value = activeRegion.value === 'ALL' ? detectedRegion : 'ALL'
}

const regionOptions = computed(() =>
  (['US', 'TH', 'UK', 'DE', 'JP'] as const).map((value) => ({
    value,
    label: `${FLAGS[value]} ${t.value.regions[value]}`,
  })),
)

const useCaseOptions = computed<{ value: UseCaseFilter; label: string; icon: typeof Server }[]>(() => [
  { value: 'Nas', label: t.value.useCases.Nas, icon: Server },
  { value: 'Enterprise', label: t.value.useCases.Enterprise, icon: Building2 },
  { value: 'ExternalBackup', label: t.value.useCases.ExternalBackup, icon: HardDrive },
  { value: 'Portable', label: t.value.useCases.Portable, icon: Laptop },
  { value: 'GamingWorkstation', label: t.value.useCases.GamingWorkstation, icon: Gamepad2 },
])

function isNvme(dt: DriveType): boolean {
  return dt === 'NvmeSsd'
}
</script>

<template>
  <section class="flex flex-col gap-5">
    <!-- Auto Geo Banner -->
    <div
      class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-200 bg-white px-4 py-3 text-sm text-slate-700 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-200"
    >
      <div class="flex items-center gap-2">
        <Globe :size="15" class="shrink-0 text-orange-600 dark:text-orange-400" />
        <span v-if="activeRegion !== 'ALL'">
          {{ t.localDeals }} <strong>{{ FLAGS[activeRegion] }} {{ t.regions[activeRegion] }}</strong> {{ t.autoDetected }}
        </span>
        <span v-else>
          <template v-if="locale === 'th'">กำลังเปรียบเทียบราคา </template>
          <template v-else>Comparing prices across </template>
          <strong>{{ t.allWorldwide }}</strong> (US, TH, UK, DE, JP)
        </span>
      </div>

      <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
        <div v-if="report" class="text-xs tabular-nums text-slate-500 dark:text-slate-400">
          {{ t.updated }}: <strong class="text-slate-700 dark:text-slate-200">{{ updatedLabel }}</strong>
          <span class="ml-2">FX: {{ report.fx_source }}</span>
        </div>
        <button
          v-if="activeRegion !== 'ALL' || detectedRegion !== 'ALL'"
          type="button"
          class="min-h-11 cursor-pointer rounded-lg border border-slate-300 px-3 text-xs font-semibold text-slate-700 transition-colors hover:border-orange-500 hover:text-orange-800 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 dark:border-slate-700 dark:text-slate-200 dark:hover:text-orange-300"
          @click="toggleGeoQuick"
        >
          {{ activeRegion === 'ALL' ? `${t.backLocalBtn} (${detectedRegion})` : t.showAllBtn }}
        </button>
      </div>
    </div>

    <!-- Loading Skeleton -->
    <div v-if="loading" class="flex flex-col gap-4" aria-busy="true" :aria-label="t.loading">
      <div class="grid gap-4 md:grid-cols-3">
        <div
          v-for="i in 3"
          :key="i"
          class="h-44 animate-pulse rounded-2xl border border-slate-200/80 bg-slate-100/80 dark:border-slate-800 dark:bg-slate-900/70"
        />
      </div>
      <div class="h-36 animate-pulse rounded-2xl border border-slate-200/80 bg-slate-100/80 dark:border-slate-800 dark:bg-slate-900/70" />
      <div
        v-for="i in 4"
        :key="i"
        class="h-24 animate-pulse rounded-2xl border border-slate-200/80 bg-slate-100/80 dark:border-slate-800 dark:bg-slate-900/70"
      />
    </div>

    <!-- Error -->
    <div
      v-else-if="error"
      class="rounded-2xl border border-rose-200 bg-rose-50 p-5 text-sm leading-6 text-rose-700 dark:border-rose-900 dark:bg-rose-950/40 dark:text-rose-300"
      role="alert"
    >
      {{ t.loadError }}
    </div>

    <template v-else>
      <!-- Filter Controls -->
      <div
        class="flex flex-col gap-3.5 rounded-2xl border border-slate-200 bg-white p-4 dark:border-slate-800 dark:bg-slate-900 sm:p-5"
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
              class="min-h-11 w-full rounded-lg border border-slate-300 bg-slate-50 py-2.5 pl-10 pr-9 text-sm text-slate-900 outline-none transition placeholder:text-slate-500 focus:border-orange-600 focus:ring-2 focus:ring-orange-600/20 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-100 dark:focus:border-orange-500"
            />
            <button
              v-if="search"
              type="button"
              :aria-label="t.clearSearch"
              class="absolute right-1 top-1/2 flex min-h-10 min-w-10 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md text-slate-400 transition hover:bg-slate-200/70 hover:text-slate-700 dark:hover:bg-slate-700 dark:hover:text-slate-200"
              @click="search = ''"
            >
              <X :size="14" />
            </button>
          </div>

          <label
            class="inline-flex min-h-11 cursor-pointer select-none items-center gap-2 rounded-lg border px-3 py-2 text-xs font-semibold transition"
            :class="
              cmrOnly
                ? 'border-emerald-500/80 bg-emerald-50 text-emerald-800 dark:border-emerald-700 dark:bg-emerald-950/50 dark:text-emerald-300'
                : 'border-slate-200 bg-slate-50/80 text-slate-700 hover:border-slate-300 dark:border-slate-700 dark:bg-slate-800/80 dark:text-slate-200'
            "
          >
            <input v-model="cmrOnly" type="checkbox" class="h-3.5 w-3.5 rounded accent-emerald-600" />
            <ShieldCheck :size="15" class="text-emerald-600 dark:text-emerald-400" />
            <span>{{ t.cmrOnly }}</span>
            <span class="group relative inline-flex items-center" @click.stop.prevent>
              <button
                type="button"
                aria-label="CMR vs SMR info"
                class="inline-flex cursor-help items-center justify-center rounded-full text-slate-400 hover:text-slate-600 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 dark:text-slate-400 dark:hover:text-slate-200"
              >
                <Info :size="13" />
              </button>
              <span
                role="tooltip"
                class="pointer-events-none invisible absolute bottom-full right-0 z-30 mb-2 w-64 rounded-xl border border-slate-200 bg-slate-900 px-3 py-2 text-left text-xs font-normal leading-relaxed text-slate-100 opacity-0 shadow-lg transition-opacity duration-150 group-hover:visible group-hover:opacity-100 group-focus-within:visible group-focus-within:opacity-100 sm:left-0 sm:right-auto sm:w-72 dark:border-slate-700 dark:bg-slate-800"
              >
                {{ t.cmrHint }}
              </span>
            </span>
          </label>

          <select
            v-model="sortBy"
            :aria-label="t.sortOffers"
            class="min-h-11 cursor-pointer rounded-lg border border-slate-300 bg-slate-50 px-3 text-xs font-semibold text-slate-700 outline-none transition focus:border-orange-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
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
          <span class="w-full text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400 sm:w-20">
            {{ t.storageLabel }}
          </span>
          <button
            type="button"
            :aria-pressed="activeType === 'ALL'"
            class="min-h-11 cursor-pointer rounded-lg border px-3 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            :class="
              activeType === 'ALL'
                ? 'border-orange-600 bg-orange-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'ALL'"
          >
            {{ t.allStorage }}
          </button>
          <button
            type="button"
            :aria-pressed="activeType === 'Hdd'"
            class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            :class="
              activeType === 'Hdd'
                ? 'border-orange-600 bg-orange-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'Hdd'"
          >
            <HardDrive :size="13" /> HDD (4TB–24TB)
          </button>
          <button
            type="button"
            :aria-pressed="activeType === 'NvmeSsd'"
            class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            :class="
              activeType === 'NvmeSsd'
                ? 'border-orange-600 bg-orange-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'NvmeSsd'"
          >
            <Zap :size="13" /> NVMe SSD (PCIe 4.0)
          </button>
        </div>

        <!-- Region -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-full text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400 sm:w-20">
            {{ t.regionLabel }}
          </span>
          <button
            type="button"
            :aria-pressed="activeRegion === 'ALL'"
            class="min-h-11 cursor-pointer rounded-lg border px-3 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            :class="
              activeRegion === 'ALL'
                ? 'border-orange-600 bg-orange-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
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
            class="min-h-11 cursor-pointer rounded-lg border px-3 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            :class="
              activeRegion === reg.value
                ? 'border-orange-600 bg-orange-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeRegion = reg.value"
          >
            {{ reg.label }}
          </button>
        </div>

        <!-- Use Case -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-full text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400 sm:w-20">
            {{ t.useCaseLabel }}
          </span>
          <button
            type="button"
            :aria-pressed="activeUseCase === 'ALL'"
            class="min-h-11 cursor-pointer rounded-lg border px-3 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            :class="
              activeUseCase === 'ALL'
                ? 'border-orange-600 bg-orange-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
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
            class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-xs font-semibold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            :class="
              activeUseCase === uc.value
                ? 'border-orange-600 bg-orange-600 text-white shadow-sm'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-orange-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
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
            <strong class="tabular-nums text-orange-700 dark:text-orange-400">
              ${{ filteredOffers[0].price_per_tb_usd.toFixed(2) }}/TB
            </strong>
            ({{ filteredOffers[0].brand }} {{ filteredOffers[0].model }})
          </span>
        </div>

        <button
          v-if="hasActiveFilters"
          type="button"
          class="inline-flex min-h-11 cursor-pointer items-center gap-1 rounded-lg border border-slate-200 bg-white px-3 text-xs font-semibold text-slate-600 transition hover:border-orange-400 hover:text-orange-800 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-300 dark:hover:text-orange-300"
          @click="resetAllFilters"
        >
          <RotateCcw :size="12" />
          {{ t.resetFilters }}
        </button>
      </div>

      <!-- Top 3 Spotlight Cards -->
      <div v-if="top3Picks.length" class="flex flex-col gap-3">
        <h2 class="flex items-center gap-2 text-lg font-semibold tracking-tight text-slate-900 dark:text-slate-100">
          <Sparkles :size="16" class="text-orange-600 dark:text-orange-400" />
          {{ t.top3Title }}
        </h2>
        <div class="grid gap-4 md:grid-cols-3">
          <article
            v-for="pick in top3Picks"
            :key="pick.key"
            :class="[
              'group flex min-w-0 flex-col justify-between gap-4 rounded-2xl border bg-white p-5 shadow-xs transition-all duration-150 hover:-translate-y-0.5 hover:shadow-md dark:bg-slate-900',
              pick.key === 'disc'
                ? 'border-emerald-200/90 hover:border-emerald-400 dark:border-emerald-800/60 dark:hover:border-emerald-600'
                : pick.key === 'pick'
                  ? 'border-sky-200/90 hover:border-sky-400 dark:border-sky-800/60 dark:hover:border-sky-600'
                  : 'border-orange-300/90 hover:border-orange-400 dark:border-orange-700/70 dark:hover:border-orange-500',
            ]"
          >
            <div>
              <div class="flex items-center justify-between gap-2">
                <span
                  :class="[
                    'inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-bold',
                    pick.key === 'disc'
                      ? 'bg-emerald-50 text-emerald-800 dark:bg-emerald-950/60 dark:text-emerald-300'
                      : pick.key === 'pick'
                        ? 'bg-sky-50 text-sky-800 dark:bg-sky-950/60 dark:text-sky-300'
                        : 'bg-orange-50 text-orange-800 dark:bg-orange-950/60 dark:text-orange-300',
                  ]"
                >
                  <component :is="pick.icon" :size="12" />
                  {{ pick.label }}
                </span>

                <span
                  v-if="pick.offer.discount_pct"
                  class="rounded-full bg-emerald-600 px-2.5 py-0.5 text-[11px] font-bold tabular-nums text-white shadow-2xs dark:bg-emerald-500 dark:text-slate-950"
                >
                  -{{ pick.offer.discount_pct.toFixed(0) }}%
                </span>
              </div>

              <h3 class="mt-3.5 min-h-12 text-base font-semibold leading-6 text-slate-900 transition-colors group-hover:text-orange-800 dark:text-slate-100 dark:group-hover:text-orange-300">
                {{ pick.offer.brand }} {{ pick.offer.model }}
              </h3>
              <p class="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
                {{ FLAGS[pick.offer.region] }} {{ pick.offer.store_name }} · <strong class="text-slate-700 dark:text-slate-200">{{ pick.offer.capacity_tb }}TB</strong>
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
                <span class="rounded-lg bg-orange-50 px-2.5 py-1 text-xs font-bold tabular-nums text-orange-800 dark:bg-orange-950/60 dark:text-orange-300">
                  ${{ pick.offer.price_per_tb_usd.toFixed(2) }}/TB
                </span>
              </div>
            </div>

            <a
              :href="pick.offer.affiliate_url"
              target="_blank"
              rel="nofollow sponsored noopener"
              class="inline-flex min-h-11 w-full items-center justify-center gap-1.5 rounded-xl bg-orange-700 px-4 text-sm font-semibold text-white shadow-xs shadow-orange-700/15 transition-all hover:bg-orange-600 hover:shadow-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 focus-visible:ring-offset-2 dark:bg-orange-600 dark:hover:bg-orange-500 dark:focus-visible:ring-offset-slate-900"
              @click="trackAffiliateClick(pick.offer, 'spotlight')"
            >
              {{ t.cta }}
              <ExternalLink :size="14" />
            </a>
          </article>
        </div>
      </div>

      <!-- Empty State -->
      <div
        v-if="!filteredOffers.length"
        class="flex flex-col items-center rounded-2xl border border-slate-200 bg-white p-8 text-center dark:border-slate-800 dark:bg-slate-900"
      >
        <p class="text-base font-bold text-slate-900 dark:text-slate-100">{{ t.noResults }}</p>
        <p class="mt-1 text-sm text-slate-500 dark:text-slate-400">{{ t.noResultsSub }}</p>
        <button
          v-if="hasActiveFilters"
          type="button"
          class="mt-4 inline-flex cursor-pointer items-center gap-1.5 rounded-xl bg-orange-700 px-4 py-2 text-xs font-semibold text-white transition hover:bg-orange-600"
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
          class="group grid min-w-0 items-center gap-4 rounded-2xl border border-slate-200/90 bg-white p-4 shadow-xs transition-all duration-150 hover:-translate-y-0.5 hover:border-orange-300 hover:shadow-md dark:border-slate-800 dark:bg-slate-900 dark:hover:border-orange-700/70 md:grid-cols-[116px_minmax(0,1fr)_164px_168px]"
        >
          <!-- $/TB + Mobile Price Header -->
          <div class="flex items-center justify-between gap-3 md:block">
            <div
              class="rounded-xl border border-orange-200/90 bg-gradient-to-b from-orange-50 to-amber-50/50 px-3 py-2.5 text-center dark:border-orange-800/70 dark:from-orange-950/50 dark:to-orange-950/20"
            >
              <div
                class="text-lg font-extrabold tabular-nums text-orange-800 dark:text-orange-300"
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
                <span v-if="offer.discount_pct" class="rounded-full bg-emerald-100 px-1.5 py-0.5 font-bold text-emerald-800 dark:bg-emerald-950/70 dark:text-emerald-300">
                  -{{ offer.discount_pct.toFixed(0) }}%
                </span>
              </div>
            </div>
          </div>

          <!-- Specs & Badges -->
          <div class="min-w-0">
            <div class="flex flex-wrap items-baseline gap-2">
              <h3 class="text-sm font-bold text-slate-900 transition-colors group-hover:text-orange-800 dark:text-slate-100 dark:group-hover:text-orange-300 sm:text-base">
                {{ offer.brand }} {{ offer.model }}
              </h3>
              <span class="font-mono text-xs text-slate-400">{{ offer.part_number }}</span>
            </div>

            <!-- Primary Specs Line (clean, scannable) -->
            <div class="mt-1.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-slate-600 dark:text-slate-300">
              <span class="inline-flex items-center gap-1 font-semibold">
                <Zap v-if="isNvme(offer.drive_type)" :size="12" class="text-sky-600 dark:text-sky-400" />
                <HardDrive v-else :size="12" class="text-orange-600 dark:text-orange-400" />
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
              <RecordingTechBadge :tech="offer.recording_tech" />
              <span
                v-if="offer.is_30d_low"
                class="inline-flex items-center gap-1 rounded-md border border-emerald-200 bg-emerald-50 px-2 py-0.5 text-[11px] font-bold text-emerald-800 dark:border-emerald-800/80 dark:bg-emerald-950/50 dark:text-emerald-300"
              >
                <TrendingDown :size="11" /> {{ t.low30d }}
              </span>
              <span
                v-if="offer.deal_badge"
                class="rounded-md border border-orange-200 bg-orange-50 px-2 py-0.5 text-[11px] font-bold text-orange-800 dark:border-orange-800/80 dark:bg-orange-950/50 dark:text-orange-300"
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
              {{ locale === 'th' && offer.highlight_th ? offer.highlight_th : offer.highlight }}
            </p>
          </div>

          <!-- Local & USD Price (Desktop) -->
          <div class="hidden md:block md:text-right">
            <div class="text-lg font-extrabold tabular-nums text-slate-900 dark:text-white">
              {{ fmtLocal(offer.currency, offer.price_local) }}
            </div>
            <div v-if="offer.list_price_local" class="mt-0.5 flex items-center justify-end gap-1.5 text-xs tabular-nums">
              <span class="text-slate-400 line-through">{{ fmtLocal(offer.currency, offer.list_price_local) }}</span>
              <span v-if="offer.discount_pct" class="rounded-full bg-emerald-100 px-1.5 py-0.5 font-bold text-emerald-800 dark:bg-emerald-950/70 dark:text-emerald-300">
                -{{ offer.discount_pct.toFixed(0) }}%
              </span>
            </div>
            <div class="mt-0.5 text-[11px] tabular-nums text-slate-500 dark:text-slate-400">
              {{ offer.currency !== 'USD' ? `≈ $${offer.price_usd.toFixed(0)} USD` : t.directUsd }}
              <template v-if="offer.avg_30d_usd"> · {{ t.avg30d }} ${{ offer.avg_30d_usd.toFixed(0) }}</template>
            </div>
          </div>

          <!-- CTA -->
          <div>
            <a
              :href="offer.affiliate_url"
              target="_blank"
              rel="nofollow sponsored noopener"
              class="inline-flex min-h-11 w-full items-center justify-center gap-1.5 rounded-xl bg-orange-700 px-4 text-sm font-semibold text-white shadow-xs shadow-orange-700/15 transition-all hover:bg-orange-600 hover:shadow-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 focus-visible:ring-offset-2 dark:bg-orange-600 dark:hover:bg-orange-500 dark:focus-visible:ring-offset-slate-900"
              @click="trackAffiliateClick(offer, 'list')"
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

    </template>
  </section>
</template>
