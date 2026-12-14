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
          'min-h-11 shrink-0 rounded-xl border px-4 py-2 text-xs font-semibold uppercase tracking-wide transition-all focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 focus-visible:ring-offset-2 dark:focus-visible:ring-offset-[#090e1a]',
          activeFilter === name
            ? 'border-orange-700 bg-orange-700 text-white shadow-xs shadow-orange-700/20 dark:border-orange-600 dark:bg-orange-600'
            : 'border-slate-300/90 bg-white text-slate-700 hover:border-orange-400 hover:bg-orange-50/50 hover:text-orange-800 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:border-orange-600 dark:hover:text-orange-300',
        ]"
        @click="activeFilter = name"
      >
        {{ label(name) }}
      </button>
    </div>
  </div>
</template>
