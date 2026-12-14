<script setup lang="ts">
import { computed, useId } from 'vue'
import { AlertTriangle, CheckCircle2, Info, Zap } from '@lucide/vue'
import { useLocale } from '@/composables/useLocale'
import { getRecordingTechMeta } from '@/lib/recordingTech'
import type { RecordingTech } from '@/types/storageDeals'

const props = withDefaults(
  defineProps<{
    tech: RecordingTech
    align?: 'left' | 'right'
  }>(),
  {
    align: 'left',
  },
)

const { locale } = useLocale()
const tooltipId = useId()

const meta = computed(() => getRecordingTechMeta(props.tech))

const toneClass = computed(() => {
  switch (meta.value?.tone) {
    case 'emerald':
      return 'border-emerald-300/90 bg-emerald-50 text-emerald-900 hover:border-emerald-400 dark:border-emerald-700/80 dark:bg-emerald-950/75 dark:text-emerald-200 dark:hover:border-emerald-500'
    case 'amber':
      return 'border-amber-300/90 bg-amber-50 text-amber-900 hover:border-amber-400 dark:border-amber-700/80 dark:bg-amber-950/75 dark:text-amber-200 dark:hover:border-amber-500'
    case 'orange':
      return 'border-orange-300/90 bg-orange-50 text-orange-900 hover:border-orange-400 dark:border-orange-700/80 dark:bg-orange-950/75 dark:text-orange-200 dark:hover:border-orange-500'
    default:
      return 'border-slate-300 bg-slate-100 text-slate-800 hover:border-slate-400 dark:border-slate-600 dark:bg-slate-800/90 dark:text-slate-200 dark:hover:border-slate-500'
  }
})

function onEscape(event: KeyboardEvent): void {
  ;(event.currentTarget as HTMLElement | null)?.blur()
}
</script>

<template>
  <span v-if="meta" class="group relative inline-flex">
    <button
      type="button"
      :aria-describedby="tooltipId"
      class="inline-flex cursor-help items-center gap-1 rounded-md border px-2 py-0.5 text-[11px] font-bold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#4f46e5] dark:focus-visible:ring-indigo-400"
      :class="toneClass"
      @keydown.escape="onEscape"
    >
      <CheckCircle2 v-if="tech === 'CMR'" :size="11" aria-hidden="true" />
      <AlertTriangle v-else-if="tech === 'SMR'" :size="11" aria-hidden="true" />
      <Zap v-else-if="tech === 'TlcDram'" :size="11" aria-hidden="true" />
      <Info v-else :size="11" aria-hidden="true" />
      <span>{{ meta.badge }}</span>
      <Info :size="10" class="opacity-70" aria-hidden="true" />
    </button>

    <span
      :id="tooltipId"
      role="tooltip"
      class="pointer-events-none invisible absolute bottom-full z-30 mb-2 w-64 rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-left text-xs font-normal leading-relaxed text-slate-100 opacity-0 shadow-lg transition-opacity duration-150 group-hover:visible group-hover:opacity-100 group-focus-within:visible group-focus-within:opacity-100 sm:w-72 dark:border-slate-600 dark:bg-slate-950"
      :class="align === 'right' ? 'right-0' : 'left-0'"
    >
      <span class="block font-semibold text-white">{{ meta.title[locale] }}</span>
      <span class="mt-0.5 block text-slate-200">{{ meta.description[locale] }}</span>
    </span>
  </span>
</template>
