<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownRight, HardDrive, Lock, ShieldCheck, Sparkles, Zap } from '@lucide/vue'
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
        visualLabel: 'ปรับภาพและวิดีโอ',
        visualDetail: 'คมชัดขึ้นอย่างเป็นธรรมชาติ',
        features: [
          { icon: Sparkles, title: 'ภาพคมชัดขึ้น', description: 'ขยายภาพและวิดีโอ 2x, 3x หรือ 4x โดยยังคงรายละเอียดให้ดูเป็นธรรมชาติ' },
          { icon: Zap, title: 'เริ่มใช้ได้ทันที', description: 'เปิดเครื่องมือแล้วทำงานต่อได้เลย ไม่ต้องติดตั้งหรือรอคิวสำหรับไฟล์ทั่วไป' },
          { icon: Lock, title: 'ข้อมูลอยู่กับคุณ', description: 'ไม่ต้องมีบัญชี ไฟล์ใช้ประมวลผลงานและไม่นำไปฝึกโมเดล' },
        ],
      }
    : {
        eyebrow: 'SOFTWARE BY INTENIQUETIC',
        title: 'Good tools should feel reassuring.',
        intro: 'Upscale media with AI, manage PDFs, and work with files on your device. Find the right tool for the job without sending your data elsewhere.',
        exploreProducts: 'Explore products',
        storageDeals: 'HDD & SSD deals',
        privacyNote: 'Your files stay yours',
        visualLabel: 'MEDIA UPSCALING',
        visualDetail: 'More detail. Still natural.',
        features: [
          { icon: Sparkles, title: 'Natural enhancement', description: 'Upscale images and video 2x, 3x, or 4x while keeping detail clean and believable.' },
          { icon: Zap, title: 'Ready when you are', description: 'Open a tool and get to work. No install or long queue for everyday files.' },
          { icon: Lock, title: 'Your files stay yours', description: 'No account required. Files are processed for the task and never used to train models.' },
        ],
      },
)
</script>

<template>
  <main class="mx-auto flex w-full max-w-6xl flex-col gap-12 overflow-y-auto px-5 py-10 sm:gap-16 sm:px-8 sm:py-14 lg:px-10">
    <header class="grid items-center gap-10 lg:grid-cols-[1.15fr_0.85fr] lg:gap-16">
      <div class="max-w-2xl">
        <p class="inline-flex items-center gap-2 rounded-full border border-orange-200/80 bg-orange-50/90 px-3 py-1 text-xs font-bold tracking-[0.16em] text-orange-800 dark:border-orange-500/30 dark:bg-orange-500/10 dark:text-orange-300">
          {{ copy.eyebrow }}
        </p>
        <h1 class="mt-5 max-w-xl text-4xl font-semibold leading-[1.08] tracking-[-0.045em] text-slate-950 dark:text-white sm:text-5xl lg:text-[3.6rem]">
          {{ copy.title }}
        </h1>
        <p class="mt-6 max-w-xl text-base leading-7 text-slate-600 dark:text-slate-300 sm:text-lg sm:leading-8">
          {{ copy.intro }}
        </p>
        <div class="mt-8 flex flex-wrap items-center gap-3.5">
          <a
            href="#products"
            class="group inline-flex min-h-12 items-center gap-2 rounded-xl bg-orange-700 px-6 text-sm font-semibold text-white shadow-md shadow-orange-700/20 transition-all hover:-translate-y-0.5 hover:bg-orange-600 hover:shadow-lg hover:shadow-orange-600/25 active:translate-y-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 focus-visible:ring-offset-2 dark:bg-orange-600 dark:hover:bg-orange-500 dark:focus-visible:ring-offset-[#090e1a]"
          >
            {{ copy.exploreProducts }}
            <ArrowDownRight :size="17" class="transition-transform group-hover:translate-x-0.5 group-hover:translate-y-0.5" />
          </a>
          <a
            href="/hdd"
            class="inline-flex min-h-12 items-center gap-2 rounded-xl border border-slate-300/90 bg-white px-5 text-sm font-semibold text-slate-800 shadow-xs transition-all hover:-translate-y-0.5 hover:border-orange-400 hover:bg-orange-50/60 hover:text-orange-800 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:border-orange-500/60 dark:hover:bg-slate-800 dark:hover:text-orange-300"
          >
            <span class="h-2 w-2 rounded-full bg-emerald-500" aria-hidden="true"></span>
            <HardDrive :size="17" class="text-orange-700 dark:text-orange-400" />
            {{ copy.storageDeals }}
          </a>
        </div>
        <p class="mt-7 inline-flex items-center gap-2 text-sm font-medium text-slate-600 dark:text-slate-400">
          <ShieldCheck :size="16" class="text-emerald-600 dark:text-emerald-400" />
          {{ copy.privacyNote }}
        </p>
      </div>

      <div class="relative mx-auto flex aspect-[1.1/1] w-full max-w-md items-center justify-center overflow-hidden rounded-3xl bg-gradient-to-br from-[#ea580c] via-[#e86b35] to-[#b45309] p-7 text-white shadow-xl shadow-orange-700/20 sm:p-10">
        <div aria-hidden="true" class="absolute inset-0 opacity-20" style="background-image: linear-gradient(135deg, transparent 49.7%, rgba(255,255,255,.55) 50%, transparent 50.3%); background-size: 28px 28px"></div>
        <div class="relative flex h-full w-full flex-col justify-between rounded-2xl border border-white/35 bg-white/5 p-5 backdrop-blur-[1px] sm:p-7">
          <div class="flex items-start justify-between gap-3">
            <p class="max-w-40 text-[11px] font-bold tracking-[0.16em]">{{ copy.visualLabel }}</p>
            <span class="h-2.5 w-2.5 rounded-full bg-amber-200 shadow-xs"></span>
          </div>
          <div>
            <p class="text-[clamp(5rem,12vw,8.5rem)] font-semibold leading-[0.82] tracking-[-0.09em]">4<span class="text-[0.42em] tracking-[-0.04em]">×</span></p>
            <p class="mt-5 max-w-40 text-sm font-medium leading-5 text-white/90">{{ copy.visualDetail }}</p>
          </div>
          <div aria-hidden="true" class="flex items-end gap-1.5">
            <span class="h-3 w-8 rounded-xs bg-white/40"></span>
            <span class="h-5 w-8 rounded-xs bg-white/55"></span>
            <span class="h-8 w-8 rounded-xs bg-white/75"></span>
            <span class="h-11 w-8 rounded-xs bg-white"></span>
            <span class="ml-2 h-px flex-1 bg-white/55"></span>
          </div>
        </div>
        <span aria-hidden="true" class="absolute -bottom-8 -right-8 h-28 w-28 rounded-full border-[18px] border-white/15"></span>
      </div>
    </header>

    <section class="grid gap-5 border-y border-slate-200/80 py-8 dark:border-slate-800 sm:grid-cols-3 sm:gap-6 sm:py-9" :aria-label="locale === 'th' ? 'จุดเด่น' : 'What to expect'">
      <article v-for="(feature, index) in copy.features" :key="feature.title" class="flex gap-4 rounded-2xl border border-slate-200/80 bg-white/80 p-5 shadow-2xs transition-all hover:border-orange-300/80 hover:shadow-sm dark:border-slate-800 dark:bg-slate-900/70 dark:hover:border-orange-800/70 sm:block">
        <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-orange-100/90 text-orange-700 dark:bg-orange-500/15 dark:text-orange-300 sm:mb-4">
          <component :is="feature.icon" :size="20" :stroke-width="1.8" />
        </div>
        <div>
          <p class="mb-1.5 text-[11px] font-bold tabular-nums tracking-[0.15em] text-orange-700/80 dark:text-orange-400/80">0{{ index + 1 }}</p>
          <h2 class="text-base font-semibold tracking-tight text-slate-900 dark:text-white">{{ feature.title }}</h2>
          <p class="mt-1.5 max-w-sm text-sm leading-6 text-slate-600 dark:text-slate-400">{{ feature.description }}</p>
        </div>
      </article>
    </section>

    <HddTopDealsSection />

    <ProductSection id="products" class="scroll-mt-24" />
  </main>
</template>
