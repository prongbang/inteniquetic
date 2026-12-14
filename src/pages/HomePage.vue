<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownRight, HardDrive, ShieldCheck } from '@lucide/vue'
import HeroIllustration from '@/components/home/HeroIllustration.vue'
import ProductSection from '@/components/launchpad/ProductSection.vue'
import HddTopDealsSection from '@/components/deals/HddTopDealsSection.vue'
import { useLocale } from '@/composables/useLocale'

const { locale } = useLocale()

const copy = computed(() =>
  locale.value === 'th'
    ? {
        eyebrow: 'ซอฟต์แวร์จาก INTENIQUETIC',
        title: 'เครื่องมือที่ดี เริ่มจากความสบายใจ',
        intro: 'ปรับภาพและวิดีโอด้วย AI จัดการ PDF และไฟล์บนอุปกรณ์ของคุณ เลือกใช้เครื่องมือได้ตรงงาน โดยไม่ต้องยกข้อมูลไปไว้ที่อื่น',
        exploreProducts: 'เลือกดูผลิตภัณฑ์',
        storageDeals: 'ดีล HDD และ SSD',
        privacyNote: 'ไฟล์ของคุณยังเป็นของคุณ',
      }
    : {
        eyebrow: 'SOFTWARE BY INTENIQUETIC',
        title: 'Good tools should feel reassuring.',
        intro: 'Upscale media with AI, manage PDFs, and work with files on your device. Find the right tool for the job without sending your data elsewhere.',
        exploreProducts: 'Explore products',
        storageDeals: 'HDD & SSD deals',
        privacyNote: 'Your files stay yours',
      },
)
</script>

<template>
  <main class="mx-auto flex w-full max-w-6xl flex-col gap-12 overflow-y-auto px-5 py-10 sm:gap-16 sm:px-8 sm:py-14 lg:px-10">
    <header class="relative grid items-center gap-10 lg:grid-cols-[1.15fr_0.85fr] lg:gap-14">
      <div aria-hidden="true" class="pointer-events-none absolute -inset-x-6 -top-10 -bottom-6 -z-10 overflow-hidden">
        <div class="absolute -top-12 left-0 h-72 w-72 rounded-full bg-indigo-500/[0.07] blur-3xl dark:bg-indigo-500/[0.14]"></div>
        <div class="absolute right-0 bottom-0 h-64 w-64 rounded-full bg-orange-500/[0.06] blur-3xl dark:bg-orange-500/[0.09]"></div>
      </div>

      <div class="max-w-2xl">
        <p class="inline-flex items-center gap-2 rounded-full border border-indigo-200/80 bg-indigo-50/90 px-3.5 py-1 text-xs font-bold tracking-[0.16em] text-indigo-700 dark:border-indigo-500/30 dark:bg-indigo-500/15 dark:text-indigo-300">
          <span class="h-1.5 w-1.5 rounded-full bg-indigo-600 dark:bg-indigo-400" aria-hidden="true"></span>
          {{ copy.eyebrow }}
        </p>
        <h1 class="mt-5 max-w-xl text-4xl font-semibold leading-[1.08] tracking-[-0.045em] text-slate-950 dark:text-white sm:text-5xl lg:text-[3.5rem]">
          {{ copy.title }}
        </h1>
        <p class="mt-6 max-w-xl text-base leading-7 text-slate-600 dark:text-slate-300 sm:text-lg sm:leading-8">
          {{ copy.intro }}
        </p>
        <div class="mt-8 flex flex-wrap items-center gap-3.5">
          <a
            href="#products"
            class="group inline-flex min-h-12 items-center gap-2 rounded-xl bg-[#ea580c] px-6 text-sm font-semibold text-white shadow-md shadow-orange-600/20 transition-all hover:-translate-y-0.5 hover:bg-orange-700 hover:shadow-lg hover:shadow-orange-600/25 active:translate-y-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#4f46e5] focus-visible:ring-offset-2 dark:hover:bg-orange-500 dark:focus-visible:ring-offset-[#090d16]"
          >
            {{ copy.exploreProducts }}
            <ArrowDownRight :size="17" class="transition-transform group-hover:translate-x-0.5 group-hover:translate-y-0.5" />
          </a>
          <a
            href="/hdd"
            class="group inline-flex min-h-12 items-center gap-2.5 rounded-xl border border-slate-300/90 bg-white px-5 text-sm font-semibold text-slate-800 shadow-xs transition-all hover:-translate-y-0.5 hover:border-indigo-300 hover:bg-indigo-50/50 hover:text-indigo-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#4f46e5] focus-visible:ring-offset-2 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:border-indigo-500/60 dark:hover:bg-slate-800 dark:hover:text-indigo-300 dark:focus-visible:ring-offset-[#090d16]"
          >
            <span class="relative flex h-2.5 w-2.5 shrink-0" aria-hidden="true">
              <span class="absolute inline-flex h-full w-full animate-ping rounded-full bg-emerald-400 opacity-75"></span>
              <span class="relative inline-flex h-2.5 w-2.5 rounded-full bg-[#059669]"></span>
            </span>
            <HardDrive :size="17" class="text-indigo-600 transition-colors group-hover:text-indigo-700 dark:text-indigo-400 dark:group-hover:text-indigo-300" />
            {{ copy.storageDeals }}
          </a>
        </div>
        <p class="mt-7 inline-flex items-center gap-2 text-sm font-medium text-slate-600 dark:text-slate-400">
          <ShieldCheck :size="16" class="text-[#059669] dark:text-emerald-400" />
          {{ copy.privacyNote }}
        </p>
      </div>

      <HeroIllustration />
    </header>

    <HddTopDealsSection />

    <ProductSection id="products" class="scroll-mt-24" />
  </main>
</template>
