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
  <div class="min-h-screen w-full bg-[#f8fafc] dark:bg-[#090d16]">
    <main class="mx-auto flex w-full max-w-6xl flex-col gap-7 px-5 py-8 sm:px-8 sm:py-10 lg:px-10">
      <header
        class="relative overflow-hidden rounded-2xl border border-indigo-200/70 bg-gradient-to-br from-indigo-50/90 via-white to-orange-50/70 p-6 shadow-xs dark:border-indigo-500/20 dark:from-indigo-950/50 dark:via-[#0f1626] dark:to-slate-900/90 sm:p-8"
      >
        <div
          class="pointer-events-none absolute -right-14 -top-14 h-48 w-48 rounded-full bg-indigo-500/10 blur-3xl dark:bg-indigo-500/20"
          aria-hidden="true"
        />
        <div class="relative max-w-3xl">
          <p
            class="inline-flex items-center gap-2 rounded-full border border-emerald-200/90 bg-emerald-50/95 px-3 py-1 text-xs font-bold uppercase tracking-[0.14em] text-emerald-800 dark:border-emerald-500/30 dark:bg-emerald-500/10 dark:text-emerald-300"
          >
            <span class="relative flex h-2 w-2" aria-hidden="true">
              <span class="absolute inline-flex h-full w-full animate-ping rounded-full bg-emerald-400 opacity-75"></span>
              <span class="relative inline-flex h-2 w-2 rounded-full bg-[#059669] dark:bg-emerald-400"></span>
            </span>
            {{ intro.eyebrow }}
          </p>
          <h1 class="mt-4 text-3xl font-bold tracking-tight text-slate-950 dark:text-white sm:text-4xl">{{ intro.title }}</h1>
          <p class="mt-2.5 text-sm leading-6 text-slate-600 dark:text-slate-300 sm:text-base sm:leading-7">{{ intro.description }}</p>
        </div>
      </header>
      <StorageDealsSection />
    </main>
  </div>
</template>
