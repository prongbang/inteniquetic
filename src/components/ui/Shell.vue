<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { Coffee, CupSoda, Heart, Moon, Sun } from '@lucide/vue'
import AppLink from '@/components/ui/AppLink.vue'
import { useLocale } from '@/composables/useLocale'

const theme = ref<'light' | 'dark'>('light')
const { locale, setLocale } = useLocale()

onMounted(() => {
  theme.value = document.documentElement.classList.contains('dark') ? 'dark' : 'light'
})

watch(theme, (mode) => {
  document.documentElement.classList.toggle('dark', mode === 'dark')
  localStorage.setItem('theme', mode)
})

function toggleTheme() {
  theme.value = theme.value === 'dark' ? 'light' : 'dark'
}
</script>

<template>
  <div
    class="min-h-screen bg-[#faf9f6] text-slate-900 dark:bg-slate-950 dark:text-slate-100"
  >
    <header
      class="sticky top-0 z-30 border-b border-slate-200/80 bg-[#faf9f6]/95 dark:border-slate-800 dark:bg-slate-950/95"
    >
      <div class="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-2 px-4 py-4 sm:px-6 lg:px-8">
        <AppLink to="/" class="flex items-center gap-2">
          <span class="grid h-8 w-8 shrink-0 place-items-center rounded-lg bg-orange-700 text-xs font-bold tracking-tight text-white">
            i.
          </span>
          <p class="text-sm font-bold text-slate-900 dark:text-slate-100">INTENIQUETIC</p>
        </AppLink>

        <nav class="flex flex-wrap items-center justify-end gap-1 text-sm font-semibold text-slate-600 dark:text-slate-300">
          <AppLink to="/port" class="min-h-10 rounded-lg px-2 py-2 text-xs transition-colors hover:text-orange-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 dark:hover:text-orange-300 sm:px-3 sm:text-sm"
            >{{ locale === 'th' ? 'คลังโปรเจกต์' : 'Developer Hub' }}</AppLink
          >
          <AppLink to="/hdd" class="min-h-10 rounded-lg px-2 py-2 text-xs transition-colors hover:text-orange-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 dark:hover:text-orange-300 sm:px-3 sm:text-sm"
            >{{ locale === 'th' ? 'ดีล HDD' : 'HDD Deals' }}</AppLink
          >
          <AppLink to="/privacy" class="min-h-10 rounded-lg px-2 py-2 text-xs transition-colors hover:text-orange-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 dark:hover:text-orange-300 sm:px-3 sm:text-sm"
            >{{ locale === 'th' ? 'ความเป็นส่วนตัว' : 'Privacy' }}</AppLink
          >

          <a
            href="https://ko-fi.com/prongbang"
            target="_blank"
            rel="noopener noreferrer"
            class="ml-1 hidden h-9 items-center gap-1.5 rounded-lg border border-slate-300/80 bg-transparent px-3 text-slate-700 transition-colors hover:border-orange-700 hover:text-orange-700 dark:border-slate-700 dark:text-slate-200 dark:hover:text-orange-300 lg:inline-flex"
            :title="locale === 'th' ? 'สนับสนุนผ่าน Ko-fi' : 'Support on Ko-fi'"
          >
            <Coffee :size="16" />
            <span class="hidden sm:inline">Ko-fi</span>
          </a>
          <a
            href="https://buymeacoffee.com/prongbang"
            target="_blank"
            rel="noopener noreferrer"
            class="hidden h-9 items-center gap-1.5 rounded-lg border border-slate-300/80 bg-transparent px-3 text-slate-700 transition-colors hover:border-orange-700 hover:text-orange-700 dark:border-slate-700 dark:text-slate-200 dark:hover:text-orange-300 lg:inline-flex"
            :title="locale === 'th' ? 'เลี้ยงกาแฟ' : 'Buy Me a Coffee'"
          >
            <CupSoda :size="16" />
            <span class="hidden sm:inline">{{ locale === 'th' ? 'กาแฟ' : 'Coffee' }}</span>
          </a>
          <a
            href="https://github.com/sponsors/prongbang"
            target="_blank"
            rel="noopener noreferrer"
            class="hidden h-9 items-center gap-1.5 rounded-lg border border-slate-300/80 bg-transparent px-3 text-slate-700 transition-colors hover:border-orange-700 hover:text-orange-700 dark:border-slate-700 dark:text-slate-200 dark:hover:text-orange-300 lg:inline-flex"
            :title="locale === 'th' ? 'สนับสนุนบน GitHub' : 'Sponsor on GitHub'"
          >
            <Heart :size="16" />
            <span class="hidden sm:inline">{{ locale === 'th' ? 'สนับสนุน' : 'Sponsor' }}</span>
          </a>

          <div
            role="group"
            :aria-label="locale === 'th' ? 'ภาษา' : 'Language'"
            class="ml-1 inline-flex h-9 items-center rounded-lg border border-slate-300/80 bg-transparent p-0.5 dark:border-slate-700"
          >
            <button
              type="button"
              aria-label="ภาษาไทย"
              :aria-pressed="locale === 'th'"
              class="h-8 rounded-md px-2 text-xs font-bold transition"
              :class="locale === 'th' ? 'bg-orange-700 text-white' : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'"
              @click="setLocale('th')"
            >
              TH
            </button>
            <button
              type="button"
              aria-label="English"
              :aria-pressed="locale === 'en'"
              class="h-8 rounded-md px-2 text-xs font-bold transition"
              :class="locale === 'en' ? 'bg-orange-700 text-white' : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'"
              @click="setLocale('en')"
            >
              EN
            </button>
          </div>

          <button
            type="button"
            class="ml-1 inline-flex h-9 w-9 items-center justify-center rounded-lg border border-slate-300/80 bg-transparent text-slate-700 transition-colors hover:border-orange-700 hover:text-orange-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 dark:border-slate-700 dark:text-slate-200 dark:hover:text-orange-300"
            :aria-label="theme === 'dark' ? (locale === 'th' ? 'โหมดสว่าง' : 'Light mode') : (locale === 'th' ? 'โหมดมืด' : 'Dark mode')"
            :title="theme === 'dark' ? (locale === 'th' ? 'โหมดสว่าง' : 'Light mode') : (locale === 'th' ? 'โหมดมืด' : 'Dark mode')"
            @click="toggleTheme"
          >
            <Sun v-if="theme === 'dark'" :size="18" />
            <Moon v-else :size="18" />
          </button>
        </nav>
      </div>
    </header>

    <slot />

    <footer
      class="border-t border-slate-200/80 bg-transparent dark:border-slate-800"
    >
      <div
        class="mx-auto flex w-full max-w-6xl flex-col gap-3 px-4 py-6 text-xs text-slate-500 dark:text-slate-400 sm:flex-row sm:items-center sm:justify-between sm:px-6 lg:px-8"
      >
        <p>&copy; 2026 INTENIQUETIC</p>
        <div class="flex flex-wrap items-center gap-x-4 gap-y-2 font-medium">
          <AppLink to="/privacy" class="hover:text-slate-700 dark:hover:text-slate-300">{{ locale === 'th' ? 'นโยบายความเป็นส่วนตัว' : 'Privacy Policy' }}</AppLink>
          <AppLink to="/port" class="hover:text-slate-700 dark:hover:text-slate-300">{{ locale === 'th' ? 'คลังโปรเจกต์' : 'Developer Hub' }}</AppLink>
          <a href="https://ko-fi.com/prongbang" target="_blank" rel="noopener noreferrer" class="hover:text-slate-700 dark:hover:text-slate-300">Ko-fi</a>
          <a href="https://buymeacoffee.com/prongbang" target="_blank" rel="noopener noreferrer" class="hover:text-slate-700 dark:hover:text-slate-300">{{ locale === 'th' ? 'เลี้ยงกาแฟ' : 'Buy Me a Coffee' }}</a>
          <a href="https://github.com/sponsors/prongbang" target="_blank" rel="noopener noreferrer" class="hover:text-slate-700 dark:hover:text-slate-300">{{ locale === 'th' ? 'สนับสนุน' : 'Sponsor' }}</a>
        </div>
      </div>
    </footer>
  </div>
</template>
