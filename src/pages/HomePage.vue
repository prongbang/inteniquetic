<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownRight, ArrowRight, HardDrive, Lock, ShieldCheck, Sparkles, Zap } from '@lucide/vue'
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
        visualLabel: 'AI UPSCALER',
        visualBadge: 'ประมวลผลบนเครื่อง',
        visualFrom: 'ต้นฉบับ',
        visualTo: 'คมชัดระดับ HD/4K',
        visualDetail: 'คมชัดขึ้นอย่างเป็นธรรมชาติ',
        clarityLabel: 'ความคมชัดรายละเอียด',
        clarityValue: '98%',
        features: [
          { icon: Sparkles, tone: 'indigo' as const, title: 'ภาพคมชัดขึ้น', description: 'ขยายภาพและวิดีโอ 2x, 3x หรือ 4x โดยยังคงรายละเอียดให้ดูเป็นธรรมชาติ' },
          { icon: Zap, tone: 'amber' as const, title: 'เริ่มใช้ได้ทันที', description: 'เปิดเครื่องมือแล้วทำงานต่อได้เลย ไม่ต้องติดตั้งหรือรอคิวสำหรับไฟล์ทั่วไป' },
          { icon: Lock, tone: 'emerald' as const, title: 'ข้อมูลอยู่กับคุณ', description: 'ไม่ต้องมีบัญชี ไฟล์ใช้ประมวลผลงานและไม่นำไปฝึกโมเดล' },
        ],
      }
    : {
        eyebrow: 'SOFTWARE BY INTENIQUETIC',
        title: 'Good tools should feel reassuring.',
        intro: 'Upscale media with AI, manage PDFs, and work with files on your device. Find the right tool for the job without sending your data elsewhere.',
        exploreProducts: 'Explore products',
        storageDeals: 'HDD & SSD deals',
        privacyNote: 'Your files stay yours',
        visualLabel: 'AI UPSCALER',
        visualBadge: 'LOCAL ENGINE',
        visualFrom: 'Source',
        visualTo: 'Crisp Detail',
        visualDetail: 'More detail. Still natural.',
        clarityLabel: 'Clarity & detail retention',
        clarityValue: '98%',
        features: [
          { icon: Sparkles, tone: 'indigo' as const, title: 'Natural enhancement', description: 'Upscale images and video 2x, 3x, or 4x while keeping detail clean and believable.' },
          { icon: Zap, tone: 'amber' as const, title: 'Ready when you are', description: 'Open a tool and get to work. No install or long queue for everyday files.' },
          { icon: Lock, tone: 'emerald' as const, title: 'Your files stay yours', description: 'No account required. Files are processed for the task and never used to train models.' },
        ],
      },
)

const toneClasses = {
  indigo: {
    card: 'hover:border-indigo-300/90 dark:hover:border-indigo-500/50',
    icon: 'bg-indigo-100/90 text-indigo-700 ring-1 ring-indigo-200/70 dark:bg-indigo-500/15 dark:text-indigo-300 dark:ring-indigo-500/25',
    number: 'text-indigo-600 dark:text-indigo-400',
  },
  amber: {
    card: 'hover:border-amber-300/90 dark:hover:border-amber-500/50',
    icon: 'bg-amber-100/90 text-amber-700 ring-1 ring-amber-200/70 dark:bg-amber-500/15 dark:text-amber-300 dark:ring-amber-500/25',
    number: 'text-amber-700 dark:text-amber-400',
  },
  emerald: {
    card: 'hover:border-emerald-300/90 dark:hover:border-emerald-500/50',
    icon: 'bg-emerald-100/90 text-emerald-700 ring-1 ring-emerald-200/70 dark:bg-emerald-500/15 dark:text-emerald-300 dark:ring-emerald-500/25',
    number: 'text-emerald-700 dark:text-emerald-400',
  },
}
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

      <div class="relative mx-auto w-full max-w-md overflow-hidden rounded-3xl border border-slate-800/90 bg-gradient-to-br from-[#0f172a] via-[#090d16] to-[#171e3a] p-6 text-white shadow-2xl shadow-indigo-950/20 dark:border-indigo-500/25 dark:shadow-black/50 sm:p-7">
        <div
          aria-hidden="true"
          class="pointer-events-none absolute inset-0 opacity-20"
          style="background-image: radial-gradient(rgba(129, 140, 248, 0.35) 1px, transparent 1px); background-size: 18px 18px"
        ></div>
        <div aria-hidden="true" class="pointer-events-none absolute -top-12 -right-12 h-40 w-40 rounded-full bg-indigo-500/25 blur-2xl"></div>
        <div aria-hidden="true" class="pointer-events-none absolute -bottom-10 -left-10 h-36 w-36 rounded-full bg-orange-500/15 blur-2xl"></div>

        <div class="relative flex flex-col gap-6 rounded-2xl border border-white/10 bg-white/[0.03] p-5 backdrop-blur-xs">
          <div class="flex items-center justify-between gap-3">
            <span class="inline-flex items-center gap-1.5 text-[11px] font-bold tracking-[0.16em] text-indigo-300">
              <Sparkles :size="13" class="text-indigo-400" />
              {{ copy.visualLabel }}
            </span>
            <span class="inline-flex items-center gap-1.5 rounded-full border border-emerald-400/25 bg-emerald-500/10 px-2.5 py-0.5 text-[11px] font-semibold text-emerald-300">
              <span class="h-1.5 w-1.5 rounded-full bg-emerald-400" aria-hidden="true"></span>
              {{ copy.visualBadge }}
            </span>
          </div>

          <div class="grid grid-cols-[1fr_auto_1.25fr] items-center gap-3">
            <div class="rounded-xl border border-slate-700/80 bg-slate-900/90 p-3.5 text-center">
              <p class="text-[11px] font-medium text-slate-400">{{ copy.visualFrom }}</p>
              <p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight text-slate-300">1<span class="text-base text-slate-400">×</span></p>
            </div>

            <div class="flex h-8 w-8 items-center justify-center rounded-full border border-indigo-400/30 bg-indigo-500/20 text-indigo-300" aria-hidden="true">
              <ArrowRight :size="15" />
            </div>

            <div class="rounded-xl border border-indigo-400/40 bg-gradient-to-br from-indigo-500/25 via-indigo-600/15 to-orange-500/15 p-3.5 text-center shadow-inner shadow-indigo-500/15">
              <p class="text-[11px] font-semibold text-indigo-200">{{ copy.visualTo }}</p>
              <p class="mt-0.5 text-4xl font-bold tabular-nums tracking-tight text-white">4<span class="text-xl font-semibold text-orange-400">×</span></p>
            </div>
          </div>

          <div class="space-y-2.5 border-t border-white/10 pt-4">
            <div class="flex items-center justify-between text-xs">
              <span class="font-medium text-slate-300">{{ copy.clarityLabel }}</span>
              <span class="font-bold tabular-nums text-emerald-300">{{ copy.clarityValue }}</span>
            </div>
            <div class="h-2 w-full overflow-hidden rounded-full bg-slate-800/90 p-0.5" aria-hidden="true">
              <div class="h-full w-[94%] rounded-full bg-gradient-to-r from-[#4f46e5] via-indigo-400 to-[#059669]"></div>
            </div>
            <p class="text-xs font-medium text-slate-400">{{ copy.visualDetail }}</p>
          </div>
        </div>
      </div>
    </header>

    <section class="grid gap-5 border-y border-slate-200/80 py-8 dark:border-slate-800 sm:grid-cols-3 sm:gap-6 sm:py-9" :aria-label="locale === 'th' ? 'จุดเด่น' : 'What to expect'">
      <article
        v-for="(feature, index) in copy.features"
        :key="feature.title"
        :class="[
          'flex gap-4 rounded-2xl border border-slate-200/85 bg-white/90 p-5 shadow-xs transition-all duration-200 hover:-translate-y-0.5 hover:shadow-md dark:border-slate-800 dark:bg-slate-900/80 sm:block',
          toneClasses[feature.tone].card,
        ]"
      >
        <div :class="['flex h-10 w-10 shrink-0 items-center justify-center rounded-xl sm:mb-4', toneClasses[feature.tone].icon]">
          <component :is="feature.icon" :size="20" :stroke-width="1.8" />
        </div>
        <div>
          <p :class="['mb-1.5 text-[11px] font-bold tabular-nums tracking-[0.15em]', toneClasses[feature.tone].number]">0{{ index + 1 }}</p>
          <h2 class="text-base font-semibold tracking-tight text-slate-900 dark:text-white">{{ feature.title }}</h2>
          <p class="mt-1.5 max-w-sm text-sm leading-6 text-slate-600 dark:text-slate-400">{{ feature.description }}</p>
        </div>
      </article>
    </section>

    <HddTopDealsSection />

    <ProductSection id="products" class="scroll-mt-24" />
  </main>
</template>
