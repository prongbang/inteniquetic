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
  <main class="hide-scrollbar mx-auto flex w-full max-w-6xl flex-col gap-8 overflow-y-auto px-4 py-8 sm:px-6 lg:px-8">
    <header
      class="relative overflow-hidden rounded-[2rem] border border-white/20 bg-gradient-to-br from-slate-950 via-blue-950 to-cyan-900 p-8 text-white shadow-[0_24px_64px_-28px_rgba(2,6,23,0.85)]"
    >
      <div class="pointer-events-none absolute inset-0 opacity-20">
        <div class="absolute -top-16 left-1/3 h-40 w-40 rounded-full bg-cyan-300 blur-3xl"></div>
        <div class="absolute -bottom-20 right-0 h-48 w-48 rounded-full bg-blue-400 blur-3xl"></div>
      </div>
      <div class="relative">
        <p class="text-xs font-semibold uppercase tracking-[0.24em] text-cyan-200/80">{{ locale === 'th' ? 'คลังโปรเจกต์' : 'Developer Hub' }}</p>
        <h1 class="mt-2 text-3xl font-extrabold tracking-tight sm:text-4xl lg:text-5xl">{{ locale === 'th' ? 'พื้นที่รวมเครื่องมือนักพัฒนา' : 'Dev Launchpad' }}</h1>
        <p class="mt-3 max-w-3xl text-sm text-slate-100/90 sm:text-base">
          {{ locale === 'th' ? 'รวมโปรเจกต์ เครื่องมือ และไลบรารีไว้ในที่เดียว ค้นหาและกรองตามเทคโนโลยี แล้วเปิดดูได้ทันที' : 'A modern catalog of projects, tools, and libraries. Search fast, filter by stack, and open workflows in one click.' }}
        </p>
      </div>
      <FilterBar v-model="query" v-model:active-filter="activeFilter" :filter-names="filterNames" />
    </header>

    <ProductSection />

    <HighlightSection />

    <section class="space-y-6">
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
    </section>
  </main>
</template>
