<script setup lang="ts">
import { computed } from 'vue'
import Section from '@/components/ui/Section.vue'
import FilterBar from '@/components/launchpad/FilterBar.vue'
import ProductSection from '@/components/launchpad/ProductSection.vue'
import HighlightSection from '@/components/launchpad/HighlightSection.vue'
import CategorySection from '@/components/launchpad/CategorySection.vue'
import { getCategories } from '@/data/categories'
import { filterLinks } from '@/lib/launchpad-utils'
import { useLaunchpadState } from '@/composables/useLaunchpadState'
import { useLocale } from '@/composables/useLocale'

const { query, activeFilter, isCollapsed, toggleCollapsed } = useLaunchpadState()
const { locale } = useLocale()

const categories = getCategories()
const filterNames = ['all', ...categories.map((c) => c.name)]
const totalLinks = categories.reduce((sum, category) => sum + category.links.length, 0)

const visibleCategories = computed(() =>
  categories
    .map((category) => {
      if (activeFilter.value !== 'all' && activeFilter.value.toLowerCase() !== category.name.toLowerCase()) {
        return null
      }

      const categoryLabels = [category.name, ...(locale.value === 'th' ? [category.nameTh] : [])]
      const queryMatchesCategory = categoryLabels.some((label) => label.toLowerCase().includes(query.value.trim().toLowerCase()))
      const links = queryMatchesCategory
        ? filterLinks(category.name, category.links, '')
        : filterLinks(category.name, category.links, query.value, categoryLabels)
      if (links.length === 0) return null

      return { ...category, links }
    })
    .filter((category): category is NonNullable<typeof category> => category !== null),
)
</script>

<template>
  <main class="mx-auto flex w-full max-w-6xl flex-col gap-12 px-5 py-10 sm:px-8 sm:py-12 lg:px-10">
    <header class="relative overflow-hidden rounded-3xl border border-indigo-200/70 bg-gradient-to-br from-indigo-50/90 via-white to-slate-50/90 p-6 shadow-xs sm:p-8 dark:border-indigo-500/20 dark:from-indigo-950/40 dark:via-slate-900/95 dark:to-slate-900/80">
      <div class="flex flex-col gap-6 sm:flex-row sm:items-end sm:justify-between">
        <div class="max-w-2xl">
          <p class="inline-flex items-center gap-2 rounded-full border border-indigo-200/80 bg-indigo-50 px-3 py-1 text-xs font-bold uppercase tracking-[0.16em] text-indigo-700 dark:border-indigo-500/30 dark:bg-indigo-500/15 dark:text-indigo-300">
            <span class="h-1.5 w-1.5 rounded-full bg-indigo-600 dark:bg-indigo-400" aria-hidden="true" />
            {{ locale === 'th' ? 'คลังโปรเจกต์' : 'Developer Hub' }}
          </p>
          <h1 class="mt-4 text-3xl font-bold tracking-tight text-slate-950 dark:text-white sm:text-4xl">
            {{ locale === 'th' ? 'พื้นที่รวมเครื่องมือนักพัฒนา' : 'Dev Launchpad' }}
          </h1>
          <p class="mt-3 text-base leading-7 text-slate-600 dark:text-slate-300">
            {{ locale === 'th' ? 'รวมโปรเจกต์ เครื่องมือ และไลบรารีไว้ในที่เดียว ค้นหาและกรองตามเทคโนโลยี แล้วเปิดดูได้ทันที' : 'A modern catalog of projects, tools, and libraries. Search fast, filter by stack, and open workflows in one click.' }}
          </p>
        </div>
        <div class="flex flex-wrap items-center gap-2.5 sm:shrink-0">
          <span class="inline-flex items-center rounded-xl border border-indigo-200/80 bg-white/80 px-3.5 py-2 text-xs font-semibold tabular-nums text-indigo-700 shadow-2xs dark:border-indigo-500/30 dark:bg-slate-900/80 dark:text-indigo-300">
            {{ locale === 'th' ? `${categories.length} หมวดหมู่` : `${categories.length} categories` }}
          </span>
          <span class="inline-flex items-center rounded-xl border border-slate-200/90 bg-white/80 px-3.5 py-2 text-xs font-semibold tabular-nums text-slate-700 shadow-2xs dark:border-slate-700/80 dark:bg-slate-900/80 dark:text-slate-300">
            {{ locale === 'th' ? `${totalLinks} ลิงก์` : `${totalLinks} links` }}
          </span>
        </div>
      </div>
    </header>

    <ProductSection />

    <HighlightSection />

    <section class="space-y-5 border-t border-slate-200 pt-7 dark:border-slate-800">
      <FilterBar v-model="query" v-model:active-filter="activeFilter" :filter-names="filterNames" />
      <div class="space-y-3">
      <Section
        v-if="visibleCategories.length === 0"
        :title="locale === 'th' ? 'ไม่พบผลลัพธ์' : 'No results'"
        :description="locale === 'th' ? 'ลองใช้คำค้นหาอื่นหรือล้างตัวกรองปัจจุบัน' : 'Try another keyword or reset the current filter.'"
      >
        <p class="text-sm font-medium text-slate-500 dark:text-slate-400">
          {{ locale === 'th' ? 'ไม่พบโปรเจกต์ที่ตรงกับคำค้นหาและหมวดหมู่ที่เลือก' : 'No projects matched your current search and category filter.' }}
        </p>
      </Section>
      <CategorySection
        v-for="category in visibleCategories"
        :key="category.name"
        :category="category"
        :is-collapsed="isCollapsed(category.name)"
        @toggle="toggleCollapsed"
      />
      </div>
    </section>
  </main>
</template>
