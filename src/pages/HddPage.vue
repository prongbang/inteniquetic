<script setup lang="ts">
import { computed } from 'vue'
import StorageDealsSection from '@/components/deals/StorageDealsSection.vue'
import { useLocale } from '@/composables/useLocale'

const { locale } = useLocale()
const intro = computed(() =>
  locale.value === 'th'
    ? { eyebrow: 'ตัวติดตามราคาพื้นที่จัดเก็บ', title: 'ดีล HDD และ SSD', description: 'เปรียบเทียบราคาและสเปกจากหลายร้านค้า เลือกภูมิภาคและประเภทไดรฟ์ที่สนใจได้' }
    : { eyebrow: 'Storage price tracker', title: 'HDD & SSD Deals', description: 'Compare prices and specifications across stores. Choose the regions and drive types you care about.' },
)
</script>

<template>
  <main class="mx-auto flex w-full max-w-6xl flex-col gap-7 px-5 py-10 sm:px-8 sm:py-12 lg:px-10">
    <header class="max-w-3xl border-b border-slate-200/80 pb-6 dark:border-slate-800">
      <p class="inline-flex items-center gap-2 rounded-full border border-orange-200/80 bg-orange-50/90 px-3 py-1 text-xs font-bold tracking-[0.16em] text-orange-800 dark:border-orange-500/30 dark:bg-orange-500/10 dark:text-orange-300">
        <span class="h-1.5 w-1.5 rounded-full bg-emerald-500" aria-hidden="true"></span>
        {{ intro.eyebrow }}
      </p>
      <h1 class="mt-4 text-3xl font-semibold tracking-tight text-slate-950 dark:text-white sm:text-4xl">{{ intro.title }}</h1>
      <p class="mt-3.5 text-base leading-7 text-slate-600 dark:text-slate-300">{{ intro.description }}</p>
    </header>
    <StorageDealsSection />
  </main>
</template>
