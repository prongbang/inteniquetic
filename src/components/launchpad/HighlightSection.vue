<script setup lang="ts">
import { ref } from 'vue'
import { Check, Copy, ExternalLink } from '@lucide/vue'
import Badge from '@/components/ui/Badge.vue'
import Button from '@/components/ui/Button.vue'
import { useLocale } from '@/composables/useLocale'

interface HighlightProject {
  title: string
  platform: string
  description: string
  descriptionTh: string
  url: string
}

const highlightProjects: HighlightProject[] = [
  {
    title: 'screen_protector',
    platform: 'Flutter',
    description:
      'Flutter plugin for protecting sensitive app screens from screenshots and screen recording.',
    descriptionTh: 'ปลั๊กอิน Flutter สำหรับปกป้องหน้าจอที่มีข้อมูลอ่อนไหวจากการจับภาพและบันทึกหน้าจอ',
    url: 'https://github.com/prongbang/screen_protector',
  },
  {
    title: 'ScreenProtectorKit',
    platform: 'Swift',
    description: 'Native iOS kit for adding screen protection behavior to privacy-sensitive screens.',
    descriptionTh: 'ชุดเครื่องมือ iOS แบบเนทีฟสำหรับเพิ่มการป้องกันหน้าจอในหน้าที่มีข้อมูลส่วนตัว',
    url: 'https://github.com/prongbang/ScreenProtectorKit',
  },
]

const copiedUrl = ref<string | null>(null)
const { locale } = useLocale()

function open(url: string) {
  window.open(url, '_blank')
}

async function copy(url: string) {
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
  <section
    class="space-y-6"
  >
    <div class="space-y-5">
      <header class="flex flex-col gap-3 border-b border-slate-200 pb-5 sm:flex-row sm:items-end sm:justify-between dark:border-slate-800">
        <div>
          <p class="text-xs font-bold tracking-[0.2em] text-orange-700 dark:text-orange-300">
            {{ locale === 'th' ? 'ผลงานเด่น' : 'Highlight' }}
          </p>
          <h2 class="mt-2 text-2xl font-semibold tracking-tight text-slate-950 dark:text-white">
            {{ locale === 'th' ? 'ไลบรารีแนะนำ' : 'Featured Libraries' }}
          </h2>
          <p class="mt-2 max-w-2xl text-sm text-slate-600 dark:text-slate-300">
            {{ locale === 'th' ? 'คัดสรรไลบรารี Flutter และ iOS ที่โดดเด่นด้านความปลอดภัย ความเป็นส่วนตัว และประสบการณ์ใช้งานบนมือถือ' : 'A curated set of standout Flutter and iOS libraries across security, privacy, and mobile UX.' }}
          </p>
        </div>
        <Badge :label="locale === 'th' ? `${highlightProjects.length} โปรเจกต์` : `${highlightProjects.length} projects`" />
      </header>

      <div class="grid gap-4 md:grid-cols-2">
        <article
          v-for="project in highlightProjects"
          :key="project.url"
          class="group flex min-w-0 flex-col rounded-2xl border border-slate-200/90 bg-white p-5 shadow-xs transition-all duration-150 hover:-translate-y-0.5 hover:border-orange-300 hover:shadow-md dark:border-slate-800 dark:bg-slate-900 dark:hover:border-orange-700/70"
        >
          <div class="flex h-full flex-col gap-4">
            <div class="flex items-center gap-2">
              <Badge :label="project.platform" :tone="project.platform === 'Flutter' ? 'sky' : 'accent'" />
              <Badge label="GitHub" tone="neutral" />
            </div>

            <div>
              <h3 class="text-base font-semibold tracking-tight text-slate-950 transition-colors group-hover:text-orange-800 dark:text-white dark:group-hover:text-orange-300">
                {{ project.title }}
              </h3>
              <p class="mt-2 text-sm leading-6 text-slate-600 dark:text-slate-300">
                {{ locale === 'th' ? project.descriptionTh : project.description }}
              </p>
            </div>

            <p
              class="truncate text-xs font-medium text-slate-500 dark:text-slate-400"
            >
              {{ project.url }}
            </p>

            <div class="mt-auto flex flex-wrap items-center gap-2 pt-1">
              <Button class="min-h-11 justify-center" :label="locale === 'th' ? 'เปิด' : 'Open'" variant="primary" :icon="ExternalLink" @click="open(project.url)" />
              <Button
                class="min-h-11 justify-center"
                :label="copiedUrl === project.url ? (locale === 'th' ? 'คัดลอกแล้ว' : 'Copied') : (locale === 'th' ? 'คัดลอก' : 'Copy')"
                variant="secondary"
                :icon="copiedUrl === project.url ? Check : Copy"
                @click="copy(project.url)"
              />
            </div>
          </div>
        </article>
      </div>
    </div>
  </section>
</template>
