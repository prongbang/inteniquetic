<script setup lang="ts">
import { computed, ref } from 'vue'
import { Check, Copy, ExternalLink } from '@lucide/vue'
import Button from '@/components/ui/Button.vue'
import { hostType, makeTitle } from '@/lib/launchpad-utils'
import { useLocale } from '@/composables/useLocale'

const props = defineProps<{ url: string }>()

const title = makeTitle(props.url)
const [host, kind] = hostType(props.url)

const copied = ref(false)
const { locale } = useLocale()
const localizedKind = computed(() =>
  locale.value === 'th' ? (kind === 'Crate' ? 'แพ็กเกจ Rust' : kind === 'Link' ? 'ลิงก์' : kind) : kind,
)

const kindTone = computed(() => {
  switch (kind) {
    case 'Crate':
      return 'border-amber-200/80 bg-amber-50 text-amber-800 dark:border-amber-500/30 dark:bg-amber-500/15 dark:text-amber-300'
    case 'GitHub':
      return 'border-indigo-200/80 bg-indigo-50 text-indigo-700 dark:border-indigo-500/30 dark:bg-indigo-500/15 dark:text-indigo-300'
    case 'Pub':
      return 'border-sky-200/80 bg-sky-50 text-sky-700 dark:border-sky-500/30 dark:bg-sky-500/15 dark:text-sky-300'
    default:
      return 'border-emerald-200/80 bg-emerald-50 text-emerald-700 dark:border-emerald-500/30 dark:bg-emerald-500/15 dark:text-emerald-300'
  }
})

function open() {
  window.open(props.url, '_blank')
}

async function copy() {
  try {
    await navigator.clipboard.writeText(props.url)
  } catch {
    return
  }
  copied.value = true
  setTimeout(() => {
    copied.value = false
  }, 1500)
}
</script>

<template>
  <article
    class="group flex min-w-0 flex-col gap-3.5 rounded-2xl border border-slate-200/90 bg-white p-5 shadow-xs transition-all duration-150 hover:-translate-y-0.5 hover:border-indigo-300 hover:shadow-md dark:border-slate-800 dark:bg-slate-900 dark:hover:border-indigo-500/50"
  >
    <div class="flex items-center gap-2 text-xs font-medium text-slate-500 dark:text-slate-400">
      <span :class="['rounded-full border px-2.5 py-0.5 font-semibold', kindTone]">{{ localizedKind }}</span>
      <span aria-hidden="true" class="text-slate-300 dark:text-slate-600">·</span>
      <span class="truncate">{{ host }}</span>
    </div>
    <h3 class="break-words text-base font-semibold leading-6 tracking-tight text-slate-950 transition-colors group-hover:text-indigo-700 dark:text-white dark:group-hover:text-indigo-300">{{ title }}</h3>
    <p class="truncate text-xs text-slate-500 dark:text-slate-400">{{ url }}</p>
    <div class="mt-auto flex flex-wrap gap-2 pt-1">
      <Button class="min-h-11 flex-1 justify-center" :label="locale === 'th' ? 'เปิด' : 'Open'" variant="primary" :icon="ExternalLink" @click="open" />
      <Button class="min-h-11 flex-1 justify-center" :label="copied ? (locale === 'th' ? 'คัดลอกแล้ว' : 'Copied') : (locale === 'th' ? 'คัดลอก' : 'Copy')" variant="secondary" :icon="copied ? Check : Copy" @click="copy" />
    </div>
  </article>
</template>
