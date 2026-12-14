<script setup lang="ts">
import { computed } from 'vue'
import { useLocale } from '@/composables/useLocale'

const { locale } = useLocale()

const labels = computed(() =>
  locale.value === 'th'
    ? {
        aria: 'ภาพประกอบระบบนิเวศผลิตภัณฑ์ของ INTENIQUETIC',
        centerTitle: 'ประมวลผลบนอุปกรณ์',
        centerSub: 'ปลอดภัย · รวดเร็ว · ไม่ต้องมีบัญชี',
        media: 'AI Upscaler',
        files: 'Tools & PDF Pro X',
        storage: 'ดีล HDD & SSD',
        privacy: 'ScreenProtector',
      }
    : {
        aria: 'Illustration of INTENIQUETIC product ecosystem',
        centerTitle: 'On-Device Suite',
        centerSub: 'Private · Fast · No Account',
        media: 'AI Upscaler',
        files: 'Tools & PDF Pro X',
        storage: 'HDD & SSD Deals',
        privacy: 'ScreenProtector',
      },
)
</script>

<template>
  <figure class="relative mx-auto w-full max-w-md select-none">
    <!-- Ambient backdrop -->
    <div
      aria-hidden="true"
      class="pointer-events-none absolute -inset-4 -z-10 rounded-[2rem] bg-gradient-to-br from-indigo-500/15 via-transparent to-orange-500/15 blur-2xl dark:from-indigo-500/20 dark:to-orange-500/15"
    />

    <div
      class="relative overflow-hidden rounded-3xl border border-slate-200/90 bg-white/90 p-5 shadow-xl shadow-slate-900/5 backdrop-blur-sm dark:border-slate-800 dark:bg-slate-900/85 dark:shadow-black/40 sm:p-6"
    >
      <svg
        viewBox="0 0 400 340"
        class="h-auto w-full"
        role="img"
        :aria-label="labels.aria"
      >
        <defs>
          <pattern id="hero-dot-grid" width="20" height="20" patternUnits="userSpaceOnUse">
            <circle cx="2" cy="2" r="1.1" class="fill-slate-300/70 dark:fill-slate-700/70" />
          </pattern>

          <linearGradient id="hero-center-grad" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#4f46e5" />
            <stop offset="100%" stop-color="#2563eb" />
          </linearGradient>

          <linearGradient id="hero-line-indigo" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#4f46e5" stop-opacity="0.55" />
            <stop offset="100%" stop-color="#4f46e5" stop-opacity="0.1" />
          </linearGradient>

          <linearGradient id="hero-line-orange" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#ea580c" stop-opacity="0.55" />
            <stop offset="100%" stop-color="#ea580c" stop-opacity="0.1" />
          </linearGradient>

          <linearGradient id="hero-line-emerald" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="#059669" stop-opacity="0.55" />
            <stop offset="100%" stop-color="#059669" stop-opacity="0.1" />
          </linearGradient>
        </defs>

        <!-- Subtle dot grid canvas -->
        <rect x="8" y="8" width="384" height="324" rx="20" fill="url(#hero-dot-grid)" />

        <!-- Concentric orbital rings -->
        <circle
          cx="200"
          cy="168"
          r="122"
          fill="none"
          stroke-dasharray="4 6"
          class="stroke-slate-300/80 dark:stroke-slate-700/80"
          stroke-width="1.25"
        />
        <circle
          cx="200"
          cy="168"
          r="76"
          fill="none"
          class="stroke-indigo-200/80 dark:stroke-indigo-500/20"
          stroke-width="1.25"
        />

        <!-- Connector paths from center hub to 4 product nodes -->
        <path
          d="M 155 138 C 128 118, 118 98, 98 84"
          fill="none"
          stroke="url(#hero-line-indigo)"
          stroke-width="2"
          stroke-linecap="round"
        />
        <path
          d="M 245 138 C 272 118, 282 98, 302 84"
          fill="none"
          stroke="url(#hero-line-orange)"
          stroke-width="2"
          stroke-linecap="round"
        />
        <path
          d="M 155 198 C 128 218, 118 238, 98 252"
          fill="none"
          stroke="url(#hero-line-emerald)"
          stroke-width="2"
          stroke-linecap="round"
        />
        <path
          d="M 245 198 C 272 218, 282 238, 302 252"
          fill="none"
          stroke="url(#hero-line-indigo)"
          stroke-width="2"
          stroke-linecap="round"
        />

        <!-- Node 1 (Top-Left): AI Upscaler / Media -->
        <g transform="translate(16, 26)">
          <rect
            width="160"
            height="68"
            rx="16"
            class="fill-white stroke-slate-200 dark:fill-slate-800/95 dark:stroke-slate-700"
            stroke-width="1.25"
          />
          <rect x="12" y="14" width="40" height="40" rx="11" class="fill-indigo-50 dark:fill-indigo-500/15" />
          <!-- Sparkle / frame icon -->
          <path
            d="M32 24 L34.2 30.2 L40.5 32.5 L34.2 34.8 L32 41 L29.8 34.8 L23.5 32.5 L29.8 30.2 Z"
            class="fill-indigo-600 dark:fill-indigo-400"
          />
          <text
            x="62"
            y="32"
            font-size="12"
            font-weight="700"
            class="fill-slate-900 dark:fill-slate-100"
          >
            {{ labels.media }}
          </text>
          <rect x="62" y="40" width="52" height="6" rx="3" class="fill-indigo-200 dark:fill-indigo-500/40" />
          <rect x="62" y="40" width="34" height="6" rx="3" class="fill-indigo-600 dark:fill-indigo-400" />
        </g>

        <!-- Node 2 (Top-Right): Tools & PDF Pro X -->
        <g transform="translate(224, 26)">
          <rect
            width="160"
            height="68"
            rx="16"
            class="fill-white stroke-slate-200 dark:fill-slate-800/95 dark:stroke-slate-700"
            stroke-width="1.25"
          />
          <rect x="12" y="14" width="40" height="40" rx="11" class="fill-amber-50 dark:fill-amber-500/15" />
          <!-- Document + grid icon -->
          <rect
            x="23"
            y="23"
            width="18"
            height="22"
            rx="3.5"
            fill="none"
            class="stroke-amber-600 dark:stroke-amber-400"
            stroke-width="2"
          />
          <line x1="27" y1="30" x2="37" y2="30" class="stroke-amber-600 dark:stroke-amber-400" stroke-width="2" stroke-linecap="round" />
          <line x1="27" y1="35" x2="34" y2="35" class="stroke-amber-600 dark:stroke-amber-400" stroke-width="2" stroke-linecap="round" />
          <text
            x="62"
            y="32"
            font-size="11.5"
            font-weight="700"
            class="fill-slate-900 dark:fill-slate-100"
          >
            {{ labels.files }}
          </text>
          <rect x="62" y="40" width="20" height="6" rx="3" class="fill-amber-500/80 dark:fill-amber-400/80" />
          <rect x="86" y="40" width="28" height="6" rx="3" class="fill-slate-200 dark:fill-slate-600" />
        </g>

        <!-- Node 3 (Bottom-Left): HDD & SSD Deals -->
        <g transform="translate(16, 244)">
          <rect
            width="160"
            height="68"
            rx="16"
            class="fill-white stroke-slate-200 dark:fill-slate-800/95 dark:stroke-slate-700"
            stroke-width="1.25"
          />
          <rect x="12" y="14" width="40" height="40" rx="11" class="fill-orange-50 dark:fill-orange-500/15" />
          <!-- Storage drive + trendline icon -->
          <rect
            x="21"
            y="26"
            width="22"
            height="16"
            rx="4"
            fill="none"
            class="stroke-orange-600 dark:stroke-orange-400"
            stroke-width="2"
          />
          <circle cx="37" cy="34" r="2" class="fill-emerald-500" />
          <line x1="25" y1="34" x2="31" y2="34" class="stroke-orange-600 dark:stroke-orange-400" stroke-width="2" stroke-linecap="round" />
          <text
            x="62"
            y="32"
            font-size="11.5"
            font-weight="700"
            class="fill-slate-900 dark:fill-slate-100"
          >
            {{ labels.storage }}
          </text>
          <!-- Mini price-drop sparkline -->
          <path
            d="M62 47 L76 42 L88 45 L104 38 L120 40"
            fill="none"
            class="stroke-emerald-600 dark:stroke-emerald-400"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </g>

        <!-- Node 4 (Bottom-Right): ScreenProtector / Privacy -->
        <g transform="translate(224, 244)">
          <rect
            width="160"
            height="68"
            rx="16"
            class="fill-white stroke-slate-200 dark:fill-slate-800/95 dark:stroke-slate-700"
            stroke-width="1.25"
          />
          <rect x="12" y="14" width="40" height="40" rx="11" class="fill-emerald-50 dark:fill-emerald-500/15" />
          <!-- Shield icon -->
          <path
            d="M32 23 L40 26.5 V33 C40 38 36.5 41.8 32 43.5 C27.5 41.8 24 38 24 33 V26.5 Z"
            fill="none"
            class="stroke-emerald-600 dark:stroke-emerald-400"
            stroke-width="2"
            stroke-linejoin="round"
          />
          <path
            d="M29 33 L31.2 35.2 L35.5 30.8"
            fill="none"
            class="stroke-emerald-600 dark:stroke-emerald-400"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
          <text
            x="62"
            y="32"
            font-size="11.5"
            font-weight="700"
            class="fill-slate-900 dark:fill-slate-100"
          >
            {{ labels.privacy }}
          </text>
          <rect x="62" y="40" width="44" height="6" rx="3" class="fill-emerald-200 dark:fill-emerald-500/35" />
          <rect x="62" y="40" width="28" height="6" rx="3" class="fill-emerald-600 dark:fill-emerald-400" />
        </g>

        <!-- Center Hub Card -->
        <g transform="translate(116, 126)">
          <rect
            width="168"
            height="84"
            rx="22"
            class="fill-white stroke-indigo-200 dark:fill-slate-900 dark:stroke-indigo-500/40"
            stroke-width="1.5"
          />
          <rect x="16" y="20" width="44" height="44" rx="14" fill="url(#hero-center-grad)" />
          <text
            x="38"
            y="47"
            text-anchor="middle"
            font-size="17"
            font-weight="800"
            fill="#ffffff"
          >
            i.
          </text>
          <text
            x="72"
            y="38"
            font-size="12.5"
            font-weight="700"
            class="fill-slate-950 dark:fill-white"
          >
            {{ labels.centerTitle }}
          </text>
          <text
            x="72"
            y="55"
            font-size="10"
            font-weight="500"
            class="fill-slate-500 dark:fill-slate-400"
          >
            {{ labels.centerSub }}
          </text>
        </g>
      </svg>
    </div>
  </figure>
</template>
