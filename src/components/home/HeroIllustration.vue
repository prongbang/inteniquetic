<script setup lang="ts">
import { computed } from 'vue'
import { FileText, ShieldCheck, Sparkles, Wrench } from '@lucide/vue'
import { useLocale } from '@/composables/useLocale'

const { locale } = useLocale()

const copy = computed(() =>
  locale.value === 'th'
    ? {
        aria: 'ภาพประกอบซอฟต์แวร์และไลบรารีจาก INTENIQUETIC',
        hubTitle: 'ประมวลผลบนอุปกรณ์',
        hubSub: 'ปลอดภัย · รวดเร็ว · ไม่ต้องมีบัญชี',
        items: [
          {
            name: 'AI Upscaler',
            meta: 'ขยายภาพ 2× – 4×',
            icon: Sparkles,
            tone: 'bg-indigo-100/90 text-indigo-700 dark:bg-indigo-500/15 dark:text-indigo-300',
            bar: 'bg-indigo-600 dark:bg-indigo-400 w-3/4',
          },
          {
            name: 'Tools Pro X',
            meta: 'iOS · Mac · Android',
            icon: Wrench,
            tone: 'bg-amber-100/90 text-amber-700 dark:bg-amber-500/15 dark:text-amber-300',
            bar: 'bg-amber-500 dark:bg-amber-400 w-2/3',
          },
          {
            name: 'PDF Pro X',
            meta: 'จัดการ PDF ในเครื่อง',
            icon: FileText,
            tone: 'bg-rose-100/90 text-rose-700 dark:bg-rose-500/15 dark:text-rose-300',
            bar: 'bg-rose-600 dark:bg-rose-400 w-4/5',
          },
          {
            name: 'ScreenProtector',
            meta: 'Flutter · Swift Kit',
            icon: ShieldCheck,
            tone: 'bg-emerald-100/90 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300',
            bar: 'bg-emerald-600 dark:bg-emerald-400 w-5/6',
          },
        ],
      }
    : {
        aria: 'Illustration of INTENIQUETIC software and libraries',
        hubTitle: 'On-Device Suite',
        hubSub: 'Private · Fast · No Account',
        items: [
          {
            name: 'AI Upscaler',
            meta: '2× – 4× Media AI',
            icon: Sparkles,
            tone: 'bg-indigo-100/90 text-indigo-700 dark:bg-indigo-500/15 dark:text-indigo-300',
            bar: 'bg-indigo-600 dark:bg-indigo-400 w-3/4',
          },
          {
            name: 'Tools Pro X',
            meta: 'iOS · Mac · Android',
            icon: Wrench,
            tone: 'bg-amber-100/90 text-amber-700 dark:bg-amber-500/15 dark:text-amber-300',
            bar: 'bg-amber-500 dark:bg-amber-400 w-2/3',
          },
          {
            name: 'PDF Pro X',
            meta: 'Local PDF Tools',
            icon: FileText,
            tone: 'bg-rose-100/90 text-rose-700 dark:bg-rose-500/15 dark:text-rose-300',
            bar: 'bg-rose-600 dark:bg-rose-400 w-4/5',
          },
          {
            name: 'ScreenProtector',
            meta: 'Flutter · Swift Kit',
            icon: ShieldCheck,
            tone: 'bg-emerald-100/90 text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300',
            bar: 'bg-emerald-600 dark:bg-emerald-400 w-5/6',
          },
        ],
      },
)
</script>

<template>
  <figure class="relative mx-auto w-full max-w-md select-none" :aria-label="copy.aria">
    <div
      aria-hidden="true"
      class="pointer-events-none absolute -inset-4 -z-10 rounded-[2rem] bg-gradient-to-br from-indigo-500/15 via-transparent to-emerald-500/15 blur-2xl dark:from-indigo-500/20 dark:to-emerald-500/15"
    />

    <div
      class="relative overflow-hidden rounded-3xl border border-slate-200/90 bg-gradient-to-br from-slate-50/90 via-white to-indigo-50/50 p-5 shadow-xl shadow-slate-900/5 dark:border-slate-800 dark:from-slate-900 dark:via-slate-900 dark:to-indigo-950/35 dark:shadow-black/40 sm:p-6"
    >
      <!-- Subtle dot grid -->
      <div
        aria-hidden="true"
        class="pointer-events-none absolute inset-0 opacity-45 dark:opacity-25"
        style="background-image: radial-gradient(rgba(100, 116, 139, 0.25) 1px, transparent 1px); background-size: 18px 18px"
      />

      <div class="relative flex flex-col gap-4">
        <!-- Center Hub -->
        <div
          class="flex items-center gap-3.5 rounded-2xl border border-indigo-200/80 bg-white/95 p-4 shadow-sm dark:border-indigo-500/30 dark:bg-slate-950/75"
        >
          <div
            class="grid h-11 w-11 shrink-0 place-items-center rounded-xl bg-gradient-to-br from-[#4f46e5] to-blue-600 text-base font-extrabold tracking-tight text-white shadow-sm shadow-indigo-600/25"
          >
            i.
          </div>
          <div class="min-w-0">
            <p class="truncate text-sm font-bold text-slate-950 dark:text-white">{{ copy.hubTitle }}</p>
            <p class="mt-0.5 truncate text-xs font-medium text-slate-500 dark:text-slate-400">{{ copy.hubSub }}</p>
          </div>
          <span
            aria-hidden="true"
            class="ml-auto h-2 w-2 shrink-0 rounded-full bg-emerald-500 ring-4 ring-emerald-500/15"
          />
        </div>

        <!-- Connector stem -->
        <div aria-hidden="true" class="mx-auto flex h-4 w-full items-center justify-center">
          <div class="h-full w-px bg-gradient-to-b from-indigo-300 to-slate-200 dark:from-indigo-500/50 dark:to-slate-700" />
        </div>

        <!-- 2x2 Software Product Grid -->
        <div class="grid grid-cols-2 gap-3">
          <div
            v-for="item in copy.items"
            :key="item.name"
            class="flex min-w-0 flex-col gap-3 rounded-2xl border border-slate-200/90 bg-white/95 p-3.5 shadow-xs dark:border-slate-800 dark:bg-slate-950/65"
          >
            <div class="flex items-center gap-2.5">
              <div :class="['grid h-9 w-9 shrink-0 place-items-center rounded-xl', item.tone]">
                <component :is="item.icon" :size="17" :stroke-width="2" />
              </div>
              <div class="min-w-0">
                <p class="truncate text-xs font-bold text-slate-900 dark:text-slate-100">{{ item.name }}</p>
                <p class="truncate text-[11px] font-medium text-slate-500 dark:text-slate-400">{{ item.meta }}</p>
              </div>
            </div>
            <div class="h-1.5 w-full overflow-hidden rounded-full bg-slate-100 dark:bg-slate-800" aria-hidden="true">
              <div :class="['h-full rounded-full', item.bar]" />
            </div>
          </div>
        </div>
      </div>
    </div>
  </figure>
</template>
