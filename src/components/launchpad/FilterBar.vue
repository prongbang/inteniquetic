<script setup lang="ts">
import SearchInput from '@/components/ui/SearchInput.vue'
import { useLocale } from '@/composables/useLocale'

defineProps<{ filterNames: string[] }>()
const query = defineModel<string>({ required: true })
const activeFilter = defineModel<string>('activeFilter', { required: true })
const { locale } = useLocale()

function label(name: string): string {
  if (name === 'all') return locale.value === 'th' ? 'ทั้งหมด' : 'All'
  if (locale.value === 'th' && name === 'Program') return 'โปรแกรม'
  return name
}
</script>

<template>
  <div class="flex flex-col gap-3">
    <div>
      <SearchInput v-model="query" :placeholder="locale === 'th' ? 'ค้นหาโปรเจกต์หรือหมวดหมู่' : 'Search projects or categories'" />
    </div>
    <div class="-mx-4 flex gap-2 overflow-x-auto px-4 pb-1 sm:mx-0 sm:flex-wrap sm:overflow-visible sm:px-0 sm:pb-0">
      <button
        v-for="name in filterNames"
        :key="name"
        type="button"
        :class="[
          'min-h-11 shrink-0 rounded-full border px-4 py-2 text-xs font-semibold uppercase tracking-wide transition-all duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 focus-visible:ring-offset-2 dark:focus-visible:ring-indigo-400 dark:focus-visible:ring-offset-[#090d16]',
          activeFilter === name
            ? 'border-indigo-600 bg-indigo-600 text-white shadow-sm shadow-indigo-600/20 dark:border-indigo-500 dark:bg-indigo-600 dark:text-white'
            : 'border-slate-200/90 bg-white text-slate-700 hover:border-indigo-300 hover:bg-indigo-50/70 hover:text-indigo-700 dark:border-slate-700/80 dark:bg-slate-900 dark:text-slate-300 dark:hover:border-indigo-500/50 dark:hover:bg-indigo-950/40 dark:hover:text-indigo-300',
        ]"
        @click="activeFilter = name"
      >
        {{ label(name) }}
      </button>
    </div>
  </div>
</template>
