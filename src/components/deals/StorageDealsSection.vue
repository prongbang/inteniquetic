<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  Award,
  ExternalLink,
  Flame,
  Globe,
  HardDrive,
  Search,
  ShieldCheck,
  Sparkles,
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
        top3Title: 'Top 3 ดีลคุ้มที่สุดวันนี้',
        topBestTb: 'คุ้มสุดต่อ TB ($/TB)',
        topDiscount: 'ลดราคาแรงที่สุด',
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
        offersText: 'รายการที่ตรวจสอบแล้ว',
        bestVal: 'คุ้มสุดตอนนี้',
        updated: 'อัปเดตล่าสุด',
        showAllBtn: 'ดูทุกประเทศ',
        backLocalBtn: 'กลับไปประเทศของฉัน',
        noResults: 'ไม่พบสินค้าที่ตรงกับตัวกรอง',
        noResultsSub: 'ลองล้างคำค้นหา หรือกดเลือกดู "ทุกประเทศ"',
        disclosure:
          'Affiliate Disclosure: ลิงก์ร้านค้าในส่วนนี้เป็นลิงก์ Affiliate หากคุณสั่งซื้อผ่านลิงก์ เราอาจได้รับค่าคอมมิชชันโดยคุณไม่ต้องจ่ายเพิ่มใดๆ',
      }
    : {
        eyebrow: 'Updated Daily · Worldwide Affiliate Tracker',
        title: 'Worldwide HDD & NVMe SSD Deals',
        subtitle: 'Compare live $/TB across US, Thailand, UK, Germany & Japan with verified CMR & DRAM specs.',
        top3Title: 'Top 3 Best Value Today',
        topBestTb: 'Best $/TB Value',
        topDiscount: 'Biggest Price Drop',
        topPick: 'Top NAS / NVMe Pick',
        storageLabel: 'Storage',
        regionLabel: 'Region',
        useCaseLabel: 'Use Case',
        allStorage: 'All Storage',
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
        updated: 'Updated',
        showAllBtn: 'Show All Regions',
        backLocalBtn: 'Back to Local Region',
        noResults: 'No matching drives found',
        noResultsSub: 'Try clearing a filter or switching Region to All.',
        disclosure:
          'Affiliate Disclosure: As an Amazon Associate and affiliate partner, we may earn a commission from qualifying purchases at no extra cost to you.',
      },
)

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
  const bestTb = [...list].sort((a, b) => a.price_per_tb_usd - b.price_per_tb_usd)[0]!
  const bestDisc = [...list].sort((a, b) => (b.discount_pct ?? 0) - (a.discount_pct ?? 0))[0]!
  const nasOrNvme = list.filter((o) => o.use_case === 'Nas' || o.use_case === 'Enterprise' || o.drive_type === 'NvmeSsd')
  const topPick = [...(nasOrNvme.length ? nasOrNvme : list)].sort((a, b) => a.price_per_tb_usd - b.price_per_tb_usd)[0]!

  return [
    { key: 'tb', variant: 'cyan', icon: Sparkles, label: t.value.topBestTb, offer: bestTb },
    { key: 'disc', variant: 'orange', icon: Flame, label: t.value.topDiscount, offer: bestDisc },
    { key: 'pick', variant: 'violet', icon: Award, label: t.value.topPick, offer: topPick },
  ]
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

const useCaseOptions: { value: UseCaseFilter; label: string }[] = [
  { value: 'Nas', label: '🖥️ NAS / RAID' },
  { value: 'Enterprise', label: '🏢 Enterprise' },
  { value: 'ExternalBackup', label: '💾 External' },
  { value: 'Portable', label: '🎒 Portable' },
  { value: 'GamingWorkstation', label: '🎮 Gaming / Creator' },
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
        <p class="mt-1 max-w-2xl text-sm text-slate-600 dark:text-slate-400">
          {{ t.subtitle }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-3">
        <div
          class="inline-flex rounded-full border border-slate-200 bg-white p-1 shadow-sm dark:border-slate-800 dark:bg-slate-900"
        >
          <button
            type="button"
            class="rounded-full px-3 py-1 text-xs font-bold transition"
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
            class="rounded-full px-3 py-1 text-xs font-bold transition"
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

        <div v-if="report" class="text-right text-xs text-slate-500 dark:text-slate-400">
          <div>
            {{ t.updated }}: <strong class="text-slate-700 dark:text-slate-200">{{ updatedLabel }}</strong>
          </div>
          <div>FX: {{ report.fx_source }}</div>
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
        class="rounded-full border border-cyan-300 bg-white px-3 py-1 text-xs font-semibold text-cyan-700 transition hover:bg-cyan-50 dark:border-cyan-800 dark:bg-slate-900 dark:text-cyan-300 dark:hover:bg-cyan-950"
        @click="toggleGeoQuick"
      >
        {{ activeRegion === 'ALL' ? `${t.backLocalBtn} (${detected.region})` : t.showAllBtn }}
      </button>
    </div>

    <!-- Loading / Error -->
    <div
      v-if="loading"
      class="rounded-3xl border border-slate-200/80 bg-white/80 p-8 text-center text-sm text-slate-500 dark:border-slate-800 dark:bg-slate-900/70 dark:text-slate-400"
    >
      Loading daily worldwide storage deals...
    </div>

    <div
      v-else-if="error"
      class="rounded-3xl border border-rose-200 bg-rose-50 p-6 text-sm text-rose-700 dark:border-rose-900 dark:bg-rose-950/40 dark:text-rose-300"
    >
      {{ error }}
    </div>

    <template v-else>
      <!-- Top 3 Spotlight Cards -->
      <div v-if="top3Picks.length" class="flex flex-col gap-3">
        <h3 class="flex items-center gap-2 text-sm font-bold uppercase tracking-wider text-slate-700 dark:text-slate-200">
          🏆 {{ t.top3Title }}
        </h3>
        <div class="grid gap-4 md:grid-cols-3">
          <article
            v-for="pick in top3Picks"
            :key="pick.key"
            class="flex flex-col justify-between gap-4 rounded-3xl border bg-white/90 p-5 shadow-[0_12px_40px_-24px_rgba(15,23,42,0.4)] backdrop-blur transition hover:-translate-y-0.5 dark:bg-slate-900/80"
            :class="
              pick.variant === 'cyan'
                ? 'border-cyan-300/80 dark:border-cyan-800/80'
                : pick.variant === 'orange'
                  ? 'border-orange-300/80 dark:border-orange-800/80'
                  : 'border-violet-300/80 dark:border-violet-800/80'
            "
          >
            <div>
              <div
                class="inline-flex items-center gap-1.5 text-xs font-extrabold uppercase tracking-wide"
                :class="
                  pick.variant === 'cyan'
                    ? 'text-cyan-700 dark:text-cyan-400'
                    : pick.variant === 'orange'
                      ? 'text-orange-600 dark:text-orange-400'
                      : 'text-violet-600 dark:text-violet-400'
                "
              >
                <component :is="pick.icon" :size="14" />
                {{ pick.label }}
              </div>
              <h4 class="mt-2 text-base font-bold text-slate-900 dark:text-slate-100">
                {{ pick.offer.brand }} {{ pick.offer.model }}
              </h4>
              <p class="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
                {{ FLAGS[pick.offer.region] }} {{ pick.offer.store_name }} · {{ pick.offer.capacity_tb }}TB
                <span v-if="pick.offer.discount_pct" class="font-bold text-emerald-600 dark:text-emerald-400">
                  · -{{ pick.offer.discount_pct.toFixed(0) }}%
                </span>
              </p>
              <div class="mt-3 flex items-baseline justify-between">
                <span class="text-xl font-extrabold text-slate-900 dark:text-white">
                  {{ fmtLocal(pick.offer.currency, pick.offer.price_local) }}
                </span>
                <span class="text-xs font-bold text-cyan-700 dark:text-cyan-400">
                  ${{ pick.offer.price_per_tb_usd.toFixed(2) }}/TB
                </span>
              </div>
            </div>

            <a
              :href="pick.offer.affiliate_url"
              target="_blank"
              rel="nofollow sponsored noopener"
              class="inline-flex w-full items-center justify-center gap-1.5 rounded-xl bg-emerald-600 px-4 py-2.5 text-sm font-bold text-white shadow-sm transition hover:bg-emerald-500"
            >
              {{ t.cta }}
              <ExternalLink :size="14" />
            </a>
          </article>
        </div>
      </div>

      <!-- Filter Controls -->
      <div
        class="flex flex-col gap-3 rounded-3xl border border-slate-200/80 bg-white/85 p-5 shadow-[0_12px_40px_-24px_rgba(15,23,42,0.35)] backdrop-blur dark:border-slate-800/80 dark:bg-slate-900/75"
      >
        <!-- Storage Type -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-16 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            {{ t.storageLabel }}
          </span>
          <button
            type="button"
            class="rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeType === 'ALL'
                ? 'border-cyan-600 bg-cyan-600 text-white'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'ALL'"
          >
            {{ t.allStorage }}
          </button>
          <button
            type="button"
            class="inline-flex items-center gap-1 rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeType === 'Hdd'
                ? 'border-cyan-600 bg-cyan-600 text-white'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'Hdd'"
          >
            <HardDrive :size="13" /> HDD (4TB–24TB)
          </button>
          <button
            type="button"
            class="inline-flex items-center gap-1 rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeType === 'NvmeSsd'
                ? 'border-violet-600 bg-violet-600 text-white'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-violet-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeType = 'NvmeSsd'"
          >
            <Zap :size="13" /> NVMe SSD (PCIe 4.0)
          </button>
        </div>

        <!-- Region -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-16 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            {{ t.regionLabel }}
          </span>
          <button
            type="button"
            class="rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeRegion === 'ALL'
                ? 'border-cyan-600 bg-cyan-600 text-white'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeRegion = 'ALL'"
          >
            🌍 {{ t.allRegions }}
          </button>
          <button
            v-for="reg in regionOptions"
            :key="reg.value"
            type="button"
            class="rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeRegion === reg.value
                ? 'border-cyan-600 bg-cyan-600 text-white'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeRegion = reg.value"
          >
            {{ reg.label }}
          </button>
        </div>

        <!-- Use Case -->
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-16 text-[11px] font-bold uppercase tracking-wider text-slate-500 dark:text-slate-400">
            {{ t.useCaseLabel }}
          </span>
          <button
            type="button"
            class="rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeUseCase === 'ALL'
                ? 'border-cyan-600 bg-cyan-600 text-white'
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
            class="rounded-full border px-3 py-1 text-xs font-semibold transition"
            :class="
              activeUseCase === uc.value
                ? 'border-cyan-600 bg-cyan-600 text-white'
                : 'border-slate-200 bg-slate-50 text-slate-700 hover:border-cyan-400 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200'
            "
            @click="activeUseCase = uc.value"
          >
            {{ uc.label }}
          </button>
        </div>

        <!-- Search + CMR + Sort -->
        <div class="mt-1 flex flex-wrap items-center gap-3">
          <div class="relative min-w-[220px] flex-1">
            <Search :size="15" class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" />
            <input
              v-model="search"
              type="search"
              :placeholder="t.searchPh"
              class="w-full rounded-xl border border-slate-200 bg-slate-50 py-2 pl-9 pr-3 text-sm text-slate-900 outline-none transition focus:border-cyan-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-100"
            />
          </div>

          <label class="inline-flex cursor-pointer items-center gap-2 text-xs font-semibold text-slate-700 dark:text-slate-200">
            <input v-model="cmrOnly" type="checkbox" class="h-4 w-4 rounded accent-emerald-600" />
            <ShieldCheck :size="15" class="text-emerald-600 dark:text-emerald-400" />
            {{ t.cmrOnly }}
          </label>

          <select
            v-model="sortBy"
            class="rounded-xl border border-slate-200 bg-slate-50 px-3 py-2 text-xs font-semibold text-slate-700 outline-none focus:border-cyan-500 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200"
          >
            <option value="per_tb">{{ t.sortPerTb }}</option>
            <option value="discount">{{ t.sortDisc }}</option>
            <option value="price_usd">{{ t.sortPrice }}</option>
            <option value="capacity">{{ t.sortCap }}</option>
          </select>
        </div>
      </div>

      <!-- Summary Bar -->
      <div class="flex flex-wrap items-center gap-4 text-xs text-slate-500 dark:text-slate-400">
        <span>
          {{ t.showing }}
          <strong class="text-slate-900 dark:text-slate-100">{{ filteredOffers.length }}</strong>
          {{ t.offersText }}
        </span>
        <span v-if="filteredOffers[0]">
          {{ t.bestVal }}:
          <strong class="text-cyan-700 dark:text-cyan-400">${{ filteredOffers[0].price_per_tb_usd.toFixed(2) }}/TB</strong>
          ({{ filteredOffers[0].brand }} {{ filteredOffers[0].model }})
        </span>
      </div>

      <!-- Offers List -->
      <div v-if="!filteredOffers.length" class="rounded-3xl border border-slate-200 bg-white p-8 text-center dark:border-slate-800 dark:bg-slate-900">
        <p class="font-bold text-slate-900 dark:text-slate-100">{{ t.noResults }}</p>
        <p class="mt-1 text-sm text-slate-500 dark:text-slate-400">{{ t.noResultsSub }}</p>
      </div>

      <div v-else class="flex flex-col gap-3">
        <article
          v-for="offer in filteredOffers"
          :key="`${offer.part_number}-${offer.region}-${offer.store_name}`"
          class="grid items-center gap-4 rounded-2xl border border-slate-200/80 bg-white/90 p-4 shadow-sm transition hover:border-cyan-400/80 hover:shadow-md dark:border-slate-800/80 dark:bg-slate-900/80 md:grid-cols-[112px_1fr_155px_170px]"
        >
          <!-- $/TB Box -->
          <div
            class="rounded-xl border px-3 py-2.5 text-center"
            :class="
              isNvme(offer.drive_type)
                ? 'border-violet-200 bg-violet-50/80 dark:border-violet-800/70 dark:bg-violet-950/40'
                : 'border-cyan-200 bg-cyan-50/80 dark:border-cyan-800/70 dark:bg-cyan-950/40'
            "
          >
            <div
              class="text-lg font-extrabold"
              :class="isNvme(offer.drive_type) ? 'text-violet-700 dark:text-violet-300' : 'text-cyan-700 dark:text-cyan-300'"
            >
              ${{ offer.price_per_tb_usd.toFixed(2) }}
            </div>
            <div class="text-[10px] font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
              {{ t.perTbUnit }}
            </div>
          </div>

          <!-- Specs & Badges -->
          <div>
            <div class="flex flex-wrap items-baseline gap-2">
              <h3 class="text-sm font-bold text-slate-900 dark:text-slate-100 sm:text-base">
                {{ offer.brand }} {{ offer.model }}
              </h3>
              <span class="font-mono text-xs text-slate-400">{{ offer.part_number }}</span>
            </div>

            <div class="mt-1.5 flex flex-wrap gap-1.5">
              <span class="rounded-md border border-slate-200 bg-slate-100 px-2 py-0.5 text-[11px] font-semibold text-slate-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200">
                {{ isNvme(offer.drive_type) ? '⚡ NVMe' : '💿 HDD' }}
              </span>
              <span class="rounded-md border border-slate-200 bg-slate-100 px-2 py-0.5 text-[11px] font-semibold text-slate-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200">
                {{ offer.capacity_tb }}TB
              </span>
              <span
                v-if="offer.recording_tech === 'CMR'"
                class="rounded-md border border-emerald-200 bg-emerald-50 px-2 py-0.5 text-[11px] font-bold text-emerald-700 dark:border-emerald-800/80 dark:bg-emerald-950/50 dark:text-emerald-300"
              >
                ✓ CMR
              </span>
              <span
                v-else-if="offer.recording_tech === 'SMR'"
                class="rounded-md border border-amber-200 bg-amber-50 px-2 py-0.5 text-[11px] font-bold text-amber-700 dark:border-amber-800/80 dark:bg-amber-950/50 dark:text-amber-300"
              >
                ⚠ SMR
              </span>
              <span
                v-else-if="offer.recording_tech === 'TlcDram'"
                class="rounded-md border border-violet-200 bg-violet-50 px-2 py-0.5 text-[11px] font-bold text-violet-700 dark:border-violet-800/80 dark:bg-violet-950/50 dark:text-violet-300"
              >
                ⚡ TLC + DRAM
              </span>
              <span class="rounded-md border border-slate-200 bg-slate-100 px-2 py-0.5 text-[11px] font-semibold text-slate-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200">
                {{ offer.speed_spec }}
              </span>
              <span class="rounded-md border border-slate-200 bg-slate-100 px-2 py-0.5 text-[11px] font-semibold text-slate-700 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200">
                {{ offer.warranty_years }}{{ t.warranty }}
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

          <!-- Local & USD Price -->
          <div class="md:text-right">
            <div class="text-lg font-extrabold text-slate-900 dark:text-white">
              {{ fmtLocal(offer.currency, offer.price_local) }}
            </div>
            <div v-if="offer.list_price_local" class="flex items-center gap-1.5 text-xs md:justify-end">
              <span class="text-slate-400 line-through">{{ fmtLocal(offer.currency, offer.list_price_local) }}</span>
              <span v-if="offer.discount_pct" class="font-bold text-emerald-600 dark:text-emerald-400">
                -{{ offer.discount_pct.toFixed(0) }}%
              </span>
            </div>
            <div class="text-[11px] text-slate-500 dark:text-slate-400">
              {{ offer.currency !== 'USD' ? `≈ $${offer.price_usd.toFixed(0)} USD` : 'Direct USD' }}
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
