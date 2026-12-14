<script setup lang="ts">
import { computed, ref } from 'vue'
import { Check, Copy, ExternalLink, FileText, Image, Shield, ShieldCheck, Smartphone, Wrench } from '@lucide/vue'
import type { Component } from 'vue'
import Button from '@/components/ui/Button.vue'
import { useLocale } from '@/composables/useLocale'

interface Product {
  name: string
  category: string
  categoryTh: string
  summary: string
  summaryTh: string
  url: string
  icon: Component
  iconTone: string
  highlights: string[]
  highlightsTh: string[]
}

const products: Product[] = [
  {
    name: 'AI Upscaler',
    category: 'Media Tool',
    categoryTh: 'เครื่องมือสื่อ',
    summary:
      'AI-powered image and video upscaling with clean enhancement workflows and 2x, 3x, and 4x output options.',
    summaryTh: 'ขยายภาพและวิดีโอด้วย AI พร้อมขั้นตอนใช้งานที่เข้าใจง่าย เลือกผลลัพธ์ได้ 2x, 3x และ 4x',
    url: 'https://prongbang.github.io/ai-upscaler/',
    icon: Image,
    iconTone: 'bg-indigo-100 text-indigo-700 ring-1 ring-indigo-200/80 dark:bg-indigo-500/15 dark:text-indigo-300 dark:ring-indigo-500/30',
    highlights: ['Image & video', 'AI enhancement', '2x / 3x / 4x'],
    highlightsTh: ['ภาพและวิดีโอ', 'ปรับภาพด้วย AI', '2x / 3x / 4x'],
  },
  {
    name: 'Tools Pro X',
    category: 'Android App',
    categoryTh: 'แอป Android',
    summary:
      'A local-first utility app for everyday file work, covering PDF, QR, image, and Zip tools without account or cloud dependency.',
    summaryTh: 'แอปเครื่องมือไฟล์ที่ประมวลผลบนอุปกรณ์ มีเครื่องมือ PDF, QR, รูปภาพ และ Zip โดยไม่ต้องมีบัญชีหรือพึ่งคลาวด์',
    url: 'https://play.google.com/store/apps/details?id=com.inteniquetic.tools&hl=en',
    icon: Smartphone,
    iconTone: 'bg-sky-100 text-sky-700 ring-1 ring-sky-200/80 dark:bg-sky-500/15 dark:text-sky-300 dark:ring-sky-500/30',
    highlights: ['PDF / QR / Image / Zip', 'Works offline', 'No account'],
    highlightsTh: ['PDF / QR / รูปภาพ / Zip', 'ใช้งานออฟไลน์', 'ไม่ต้องมีบัญชี'],
  },
  {
    name: 'Tools Pro X',
    category: 'iOS & macOS App',
    categoryTh: 'แอป iOS และ macOS',
    summary:
      'All-in-one offline utility app for iPhone, iPad, and Mac covering PDF, QR, image, Zip, Beauty Studio, and Webview Lab without an account.',
    summaryTh:
      'แอปเครื่องมือสารพัดประโยชน์แบบออฟไลน์สำหรับ iPhone, iPad และ Mac ครบทั้ง PDF, QR, รูปภาพ, Zip, Beauty Studio และ Webview Lab โดยไม่ต้องมีบัญชี',
    url: 'https://apps.apple.com/us/app/tools-pro-x/id6814553056',
    icon: Wrench,
    iconTone: 'bg-amber-100 text-amber-700 ring-1 ring-amber-200/80 dark:bg-amber-500/15 dark:text-amber-300 dark:ring-amber-500/30',
    highlights: ['PDF / QR / Image / Zip', 'iOS / iPadOS / macOS', 'Offline & private'],
    highlightsTh: ['PDF / QR / รูปภาพ / Zip', 'iOS / iPadOS / macOS', 'ออฟไลน์และเป็นส่วนตัว'],
  },
  {
    name: 'PDF Pro X',
    category: 'Android App',
    categoryTh: 'แอป Android',
    summary:
      'A powerful PDF manager for your device, built for privacy and security with fast, on-device processing.',
    summaryTh: 'จัดการ PDF บนอุปกรณ์ได้รวดเร็ว เน้นความเป็นส่วนตัวและความปลอดภัยด้วยการประมวลผลในเครื่อง',
    url: 'https://play.google.com/store/apps/details?id=tech.otel.pdfprox&hl=en',
    icon: FileText,
    iconTone: 'bg-rose-100 text-rose-700 ring-1 ring-rose-200/80 dark:bg-rose-500/15 dark:text-rose-300 dark:ring-rose-500/30',
    highlights: ['On-device PDF tools', 'Privacy & security', 'Fast & lightweight'],
    highlightsTh: ['เครื่องมือ PDF ในเครื่อง', 'ความเป็นส่วนตัวและปลอดภัย', 'รวดเร็วและเบา'],
  },
  {
    name: 'ScreenProtectorKit',
    category: 'iOS Library',
    categoryTh: 'ไลบรารี iOS',
    summary:
      'Open-source Swift kit that blocks screenshots and screen recording on privacy-sensitive iOS screens.',
    summaryTh: 'ไลบรารี Swift แบบโอเพนซอร์สสำหรับป้องกันภาพหน้าจอและการบันทึกหน้าจอในหน้าที่มีข้อมูลส่วนตัวบน iOS',
    url: 'https://github.com/prongbang/ScreenProtectorKit',
    icon: Shield,
    iconTone: 'bg-emerald-100 text-emerald-700 ring-1 ring-emerald-200/80 dark:bg-emerald-500/15 dark:text-emerald-300 dark:ring-emerald-500/30',
    highlights: ['SwiftUI & UIKit', 'Apache 2.0', 'Free & open source'],
    highlightsTh: ['SwiftUI และ UIKit', 'Apache 2.0', 'ฟรีและโอเพนซอร์ส'],
  },
  {
    name: 'screen_protector',
    category: 'Flutter Library',
    categoryTh: 'ไลบรารี Flutter',
    summary:
      'Flutter plugin for protecting sensitive app screens from screenshots and screen recording on iOS and Android.',
    summaryTh:
      'ปลั๊กอิน Flutter สำหรับปกป้องหน้าจอที่มีข้อมูลอ่อนไหวจากการจับภาพและบันทึกหน้าจอบน iOS และ Android',
    url: 'https://github.com/prongbang/screen_protector',
    icon: ShieldCheck,
    iconTone: 'bg-teal-100 text-teal-700 ring-1 ring-teal-200/80 dark:bg-teal-500/15 dark:text-teal-300 dark:ring-teal-500/30',
    highlights: ['iOS & Android', 'Screenshot block', 'Free & open source'],
    highlightsTh: ['iOS และ Android', 'ป้องกันแคปหน้าจอ', 'ฟรีและโอเพนซอร์ส'],
  },
]

const copiedUrl = ref<string | null>(null)
const { locale } = useLocale()
const text = computed(() =>
  locale.value === 'th'
    ? {
        label: 'ผลิตภัณฑ์',
        title: 'ผลิตภัณฑ์ที่สร้างขึ้น',
        description: 'เครื่องมือที่พร้อมใช้งาน ตั้งแต่การปรับปรุงสื่อด้วย AI ไปจนถึงเครื่องมือไฟล์บนมือถือ',
        productCount: (count: number) => `${count} ผลิตภัณฑ์`,
        open: 'เปิดผลิตภัณฑ์',
        copyLink: 'คัดลอกลิงก์',
        copied: 'คัดลอกแล้ว',
      }
    : {
        label: 'Product',
        title: 'Built Products',
        description: 'Finished tools users can open today, from AI media enhancement to practical mobile utilities.',
        productCount: (count: number) => `${count} products`,
        open: 'Open product',
        copyLink: 'Copy link',
        copied: 'Copied',
      },
)
const localizedProducts = computed(() =>
  products.map((product) => ({
    ...product,
    category: locale.value === 'th' ? product.categoryTh : product.category,
    summary: locale.value === 'th' ? product.summaryTh : product.summary,
    highlights: locale.value === 'th' ? product.highlightsTh : product.highlights,
  })),
)

function open(url: string) {
  window.open(url, '_blank')
}

async function copyUrl(url: string) {
  try {
    await navigator.clipboard.writeText(url)
  } catch {
    return
  }
  copiedUrl.value = url
  setTimeout(() => {
    if (copiedUrl.value === url) copiedUrl.value = null
  }, 1500)
}
</script>

<template>
  <section class="space-y-6">
    <header class="flex flex-col gap-3 border-b border-slate-200 pb-5 sm:flex-row sm:items-end sm:justify-between dark:border-slate-800">
        <div>
          <p class="text-xs font-bold uppercase tracking-[0.2em] text-indigo-600 dark:text-indigo-400">
            {{ text.label }}
          </p>
          <h2 class="mt-2 text-2xl font-semibold tracking-tight text-slate-950 sm:text-3xl dark:text-white">{{ text.title }}</h2>
          <p class="mt-2 max-w-2xl text-sm text-slate-600 dark:text-slate-300">
            {{ text.description }}
          </p>
        </div>
        <span class="inline-flex w-fit items-center rounded-full border border-indigo-200/80 bg-indigo-50 px-3 py-1 text-xs font-semibold tabular-nums text-indigo-700 dark:border-indigo-500/30 dark:bg-indigo-500/15 dark:text-indigo-300">
          {{ text.productCount(products.length) }}
        </span>
      </header>

      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <article
          v-for="product in localizedProducts"
          :key="product.url"
          class="group flex min-w-0 flex-col rounded-2xl border border-slate-200/90 bg-white p-5 shadow-xs transition-all duration-150 hover:-translate-y-0.5 hover:border-indigo-300 hover:shadow-md dark:border-slate-800 dark:bg-slate-900 dark:hover:border-indigo-500/50"
        >
          <div class="flex h-full flex-col gap-4">
            <div class="flex items-center gap-3">
              <div
                :class="[
                  'grid h-11 w-11 shrink-0 place-items-center rounded-xl transition-transform duration-150 group-hover:scale-105',
                  product.iconTone,
                ]"
              >
                <component :is="product.icon" :size="22" />
              </div>
              <div class="min-w-0">
                <h3 class="text-base font-semibold tracking-tight text-slate-950 transition-colors group-hover:text-indigo-700 dark:text-white dark:group-hover:text-indigo-300">
                  {{ product.name }}
                </h3>
                <p class="mt-1 text-xs font-semibold uppercase tracking-[0.16em] text-slate-500 dark:text-slate-400">
                  {{ product.category }}
                </p>
              </div>
            </div>

            <p class="text-sm leading-6 text-slate-600 dark:text-slate-300">{{ product.summary }}</p>

            <div class="flex flex-wrap gap-2">
              <span
                v-for="highlight in product.highlights"
                :key="highlight"
                class="border-l-2 border-indigo-500/70 pl-2 text-xs leading-5 text-slate-600 dark:border-indigo-400/70 dark:text-slate-300"
              >
                {{ highlight }}
              </span>
            </div>

            <p
              class="truncate text-xs font-medium text-slate-500 dark:text-slate-400"
            >
              {{ product.url }}
            </p>

            <div class="mt-auto flex flex-wrap items-center gap-2 pt-1">
              <Button class="min-h-11 flex-1 justify-center" :label="text.open" variant="primary" :icon="ExternalLink" @click="open(product.url)" />
              <Button
                class="min-h-11 flex-1 justify-center"
                :label="copiedUrl === product.url ? text.copied : text.copyLink"
                variant="secondary"
                :icon="copiedUrl === product.url ? Check : Copy"
                @click="copyUrl(product.url)"
              />
            </div>
          </div>
        </article>
      </div>
  </section>
</template>
