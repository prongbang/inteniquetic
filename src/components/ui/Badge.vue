<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    label: string
    tone?: 'neutral' | 'accent' | 'indigo' | 'coral' | 'emerald' | 'sky' | 'amber'
  }>(),
  { tone: 'neutral' },
)

const toneClasses = computed(() => {
  switch (props.tone) {
    case 'accent':
    case 'indigo':
      return 'border-indigo-200 bg-indigo-50 text-indigo-800 dark:border-indigo-800/70 dark:bg-indigo-950/60 dark:text-indigo-300'
    case 'coral':
      return 'border-orange-200 bg-orange-50 text-orange-800 dark:border-orange-800/70 dark:bg-orange-950/60 dark:text-orange-300'
    case 'emerald':
      return 'border-emerald-200 bg-emerald-50 text-emerald-800 dark:border-emerald-800/70 dark:bg-emerald-950/60 dark:text-emerald-300'
    case 'sky':
      return 'border-sky-200 bg-sky-50 text-sky-800 dark:border-sky-800/70 dark:bg-sky-950/60 dark:text-sky-300'
    case 'amber':
      return 'border-amber-200 bg-amber-50 text-amber-800 dark:border-amber-800/70 dark:bg-amber-950/60 dark:text-amber-300'
    default:
      return 'border-slate-200 bg-slate-50 text-slate-700 dark:border-slate-700 dark:bg-slate-800/90 dark:text-slate-300'
  }
})
</script>

<template>
  <span
    :class="[
      'inline-flex items-center rounded-full border px-2.5 py-1 text-xs font-semibold',
      toneClasses,
    ]"
  >
    {{ label }}
  </span>
</template>
