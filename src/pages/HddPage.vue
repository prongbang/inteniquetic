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
  <main class="mx-auto flex w-full max-w-6xl flex-col gap-8 px-4 py-8 sm:px-6 lg:px-8">
    <header class="rounded-3xl border border-cyan-200/70 bg-gradient-to-br from-cyan-50 via-white to-slate-50 p-6 shadow-[0_12px_40px_-20px_rgba(8,145,178,0.35)] dark:border-cyan-900/70 dark:from-slate-950 dark:via-slate-900 dark:to-cyan-950/40 sm:p-8">
      <p class="text-xs font-semibold uppercase tracking-[0.2em] text-cyan-700 dark:text-cyan-300">{{ intro.eyebrow }}</p>
      <h1 class="mt-2 text-3xl font-extrabold tracking-tight text-slate-950 dark:text-white sm:text-4xl">{{ intro.title }}</h1>
      <p class="mt-2 max-w-3xl text-sm text-slate-600 dark:text-slate-300">{{ intro.description }}</p>
    </header>
    <StorageDealsSection />
  </main>
</template>
