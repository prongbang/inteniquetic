<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { Moon, Sun } from '@lucide/vue'
import AppLink from '@/components/ui/AppLink.vue'
import { useLocale } from '@/composables/useLocale'
import { useRoute } from '@/lib/router'

const theme = ref<'light' | 'dark'>('light')
const { locale, setLocale } = useLocale()
const path = useRoute()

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
    class="min-h-screen bg-[#f8fafc] text-slate-900 transition-colors duration-200 dark:bg-[#090d16] dark:text-slate-100"
  >
    <header
      class="sticky top-0 z-30 border-b border-slate-200/80 bg-[#f8fafc]/85 backdrop-blur-md transition-colors duration-200 dark:border-slate-800/80 dark:bg-[#090d16]/85"
    >
      <div class="mx-auto grid w-full max-w-6xl grid-cols-[1fr_auto] items-center gap-x-4 gap-y-2 px-4 py-3 sm:grid-cols-[auto_1fr_auto] sm:px-6 lg:px-8">
        <AppLink to="/" class="group flex items-center gap-2.5 rounded-xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 focus-visible:ring-offset-2 dark:focus-visible:ring-indigo-400 dark:focus-visible:ring-offset-[#090d16]">
          <span class="grid h-8 w-8 shrink-0 place-items-center rounded-xl bg-gradient-to-br from-indigo-600 to-violet-600 text-xs font-bold tracking-tight text-white shadow-sm shadow-indigo-600/25 ring-1 ring-indigo-500/20 transition-transform duration-150 group-hover:scale-105">
            i.
          </span>
          <p class="text-sm font-bold tracking-tight text-slate-900 dark:text-slate-100">INTENIQUETIC</p>
        </AppLink>

        <nav class="col-span-2 row-start-2 flex flex-wrap items-center gap-1.5 border-t border-slate-200/80 pt-2 text-sm font-semibold dark:border-slate-800/80 sm:col-span-1 sm:col-start-2 sm:row-start-1 sm:justify-center sm:border-0 sm:pt-0">
          <AppLink
            to="/port"
            :aria-current="path === '/port' ? 'page' : undefined"
            :class="[
              'inline-flex min-h-10 items-center rounded-xl px-3.5 py-2 text-xs transition-all duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 dark:focus-visible:ring-indigo-400 sm:text-sm',
              path === '/port'
                ? 'border border-indigo-200/90 bg-indigo-50 text-indigo-700 shadow-2xs dark:border-indigo-500/35 dark:bg-indigo-500/15 dark:text-indigo-300'
                : 'text-slate-600 hover:bg-indigo-50/70 hover:text-indigo-700 dark:text-slate-300 dark:hover:bg-slate-800/80 dark:hover:text-indigo-300',
            ]"
            >{{ locale === 'th' ? 'คลังโปรเจกต์' : 'Developer Hub' }}</AppLink
          >
          <AppLink
            to="/hdd"
            :aria-current="path === '/hdd' ? 'page' : undefined"
            :class="[
              'inline-flex min-h-10 items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs transition-all duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 dark:focus-visible:ring-indigo-400 sm:text-sm',
              path === '/hdd'
                ? 'border border-indigo-200/90 bg-indigo-50 text-indigo-700 shadow-2xs dark:border-indigo-500/35 dark:bg-indigo-500/15 dark:text-indigo-300'
                : 'text-slate-600 hover:bg-indigo-50/70 hover:text-indigo-700 dark:text-slate-300 dark:hover:bg-slate-800/80 dark:hover:text-indigo-300',
            ]"
            ><span>{{ locale === 'th' ? 'ดีล HDD' : 'HDD Deals' }}</span><span class="h-1.5 w-1.5 rounded-full bg-emerald-600 dark:bg-emerald-400" aria-hidden="true"></span></AppLink
          >
          <AppLink
            to="/privacy"
            :aria-current="path === '/privacy' ? 'page' : undefined"
            :class="[
              'inline-flex min-h-10 items-center rounded-xl px-3.5 py-2 text-xs transition-all duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 dark:focus-visible:ring-indigo-400 sm:text-sm',
              path === '/privacy'
                ? 'border border-indigo-200/90 bg-indigo-50 text-indigo-700 shadow-2xs dark:border-indigo-500/35 dark:bg-indigo-500/15 dark:text-indigo-300'
                : 'text-slate-600 hover:bg-indigo-50/70 hover:text-indigo-700 dark:text-slate-300 dark:hover:bg-slate-800/80 dark:hover:text-indigo-300',
            ]"
            >{{ locale === 'th' ? 'ความเป็นส่วนตัว' : 'Privacy' }}</AppLink
          >
        </nav>

        <div class="col-start-2 row-start-1 flex items-center justify-end gap-2 sm:col-start-3">
          <div
            role="group"
            :aria-label="locale === 'th' ? 'ภาษา' : 'Language'"
            class="inline-flex h-10 items-center rounded-xl border border-slate-300/80 bg-white/90 p-0.5 shadow-2xs dark:border-slate-700/80 dark:bg-slate-900/90"
          >
            <button
              type="button"
              aria-label="ภาษาไทย"
              :aria-pressed="locale === 'th'"
              class="h-9 rounded-lg px-2.5 text-xs font-bold transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 dark:focus-visible:ring-indigo-400"
              :class="locale === 'th' ? 'bg-indigo-600 text-white shadow-xs' : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'"
              @click="setLocale('th')"
            >
              TH
            </button>
            <button
              type="button"
              aria-label="English"
              :aria-pressed="locale === 'en'"
              class="h-9 rounded-lg px-2.5 text-xs font-bold transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 dark:focus-visible:ring-indigo-400"
              :class="locale === 'en' ? 'bg-indigo-600 text-white shadow-xs' : 'text-slate-600 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'"
              @click="setLocale('en')"
            >
              EN
            </button>
          </div>

          <button
            type="button"
            class="inline-flex h-10 w-10 items-center justify-center rounded-xl border border-slate-300/80 bg-white/90 text-slate-700 shadow-2xs transition-colors duration-150 hover:border-indigo-400 hover:bg-indigo-50/60 hover:text-indigo-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 dark:border-slate-700/80 dark:bg-slate-900/90 dark:text-slate-200 dark:hover:border-indigo-500/60 dark:hover:bg-slate-800 dark:hover:text-indigo-300 dark:focus-visible:ring-indigo-400"
            :aria-label="theme === 'dark' ? (locale === 'th' ? 'โหมดสว่าง' : 'Light mode') : (locale === 'th' ? 'โหมดมืด' : 'Dark mode')"
            :title="theme === 'dark' ? (locale === 'th' ? 'โหมดสว่าง' : 'Light mode') : (locale === 'th' ? 'โหมดมืด' : 'Dark mode')"
            @click="toggleTheme"
          >
            <Sun v-if="theme === 'dark'" :size="18" />
            <Moon v-else :size="18" />
          </button>
        </div>
      </div>
    </header>

    <slot />

    <footer
      class="mt-12 border-t border-slate-200/80 bg-white/60 transition-colors duration-200 dark:border-slate-800/80 dark:bg-slate-950/50"
    >
      <div
        class="mx-auto flex w-full max-w-6xl flex-col gap-3 px-4 py-7 text-xs text-slate-600 dark:text-slate-400 sm:flex-row sm:items-center sm:justify-between sm:px-6 lg:px-8"
      >
        <p class="font-medium">&copy; 2026 INTENIQUETIC</p>
        <div class="flex flex-wrap items-center gap-x-5 gap-y-2 font-medium">
          <AppLink to="/privacy" class="transition-colors hover:text-indigo-600 dark:hover:text-indigo-400">{{ locale === 'th' ? 'นโยบายความเป็นส่วนตัว' : 'Privacy Policy' }}</AppLink>
          <AppLink to="/port" class="transition-colors hover:text-indigo-600 dark:hover:text-indigo-400">{{ locale === 'th' ? 'คลังโปรเจกต์' : 'Developer Hub' }}</AppLink>
          <AppLink to="/hdd" class="transition-colors hover:text-indigo-600 dark:hover:text-indigo-400">{{ locale === 'th' ? 'ดีล HDD' : 'HDD Deals' }}</AppLink>
          <a href="https://ko-fi.com/prongbang" target="_blank" rel="noopener noreferrer" class="transition-colors hover:text-indigo-600 dark:hover:text-indigo-400">Ko-fi</a>
          <a href="https://buymeacoffee.com/prongbang" target="_blank" rel="noopener noreferrer" class="transition-colors hover:text-indigo-600 dark:hover:text-indigo-400">{{ locale === 'th' ? 'เลี้ยงกาแฟ' : 'Buy Me a Coffee' }}</a>
          <a href="https://github.com/sponsors/prongbang" target="_blank" rel="noopener noreferrer" class="transition-colors hover:text-indigo-600 dark:hover:text-indigo-400">{{ locale === 'th' ? 'สนับสนุน' : 'Sponsor' }}</a>
        </div>
      </div>
    </footer>
  </div>
</template>
