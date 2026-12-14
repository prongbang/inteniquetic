<script setup lang="ts">
import { Search, X } from '@lucide/vue'

defineProps<{ placeholder?: string }>()
const query = defineModel<string>({ required: true })
</script>

<template>
  <div class="relative">
    <Search
      :size="16"
      class="pointer-events-none absolute left-4 top-1/2 -translate-y-1/2 text-slate-400 dark:text-slate-500"
    />
    <input
      v-model="query"
      type="search"
      :placeholder="placeholder"
      class="min-h-12 w-full rounded-xl border border-slate-300/90 bg-white px-4 pl-11 pr-11 text-sm text-slate-900 shadow-xs outline-none transition-all duration-150 placeholder:text-slate-500 focus:border-indigo-600 focus:ring-3 focus:ring-indigo-600/15 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100 dark:placeholder:text-slate-400 dark:focus:border-indigo-400 dark:focus:ring-indigo-400/20"
    />
    <button
      v-if="query"
      type="button"
      aria-label="Clear search"
      class="absolute right-1.5 top-1/2 flex h-9 w-9 -translate-y-1/2 items-center justify-center rounded-lg text-slate-400 transition-colors hover:bg-indigo-50 hover:text-indigo-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 dark:hover:bg-slate-800 dark:hover:text-indigo-300 dark:focus-visible:ring-indigo-400"
      @click="query = ''"
    >
      <X :size="15" />
    </button>
  </div>
</template>
