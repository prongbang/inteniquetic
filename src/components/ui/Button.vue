<script setup lang="ts">
import { cva, type VariantProps } from 'class-variance-authority'
import type { Component } from 'vue'
import { cn } from '@/lib/utils'

const buttonVariants = cva(
  'inline-flex items-center gap-1.5 whitespace-nowrap rounded-xl px-3.5 py-2 text-sm font-semibold transition-all duration-150 hover:-translate-y-0.5 active:translate-y-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-600 focus-visible:ring-offset-2 dark:focus-visible:ring-indigo-400 dark:focus-visible:ring-offset-slate-950 disabled:pointer-events-none disabled:opacity-50',
  {
    variants: {
      variant: {
        primary:
          'bg-indigo-600 text-white shadow-sm shadow-indigo-600/20 hover:bg-indigo-700 hover:shadow-md hover:shadow-indigo-600/25 dark:bg-indigo-600 dark:hover:bg-indigo-700',
        cta:
          'bg-orange-700 text-white shadow-sm shadow-orange-700/25 hover:bg-orange-600 hover:shadow-md hover:shadow-orange-600/30 dark:bg-orange-700 dark:hover:bg-orange-600',
        secondary:
          'border border-slate-300/90 bg-white text-slate-800 shadow-xs hover:border-indigo-400 hover:bg-indigo-50/70 hover:text-indigo-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:border-indigo-500/60 dark:hover:bg-slate-800 dark:hover:text-indigo-300',
      },
    },
    defaultVariants: {
      variant: 'secondary',
    },
  },
)

withDefaults(
  defineProps<{
    label: string
    variant?: VariantProps<typeof buttonVariants>['variant']
    icon?: Component
  }>(),
  { variant: 'secondary' },
)

defineEmits<{ click: [] }>()
</script>

<template>
  <button type="button" :class="cn(buttonVariants({ variant }))" @click="$emit('click')">
    <component :is="icon" v-if="icon" :size="16" />
    <span>{{ label }}</span>
  </button>
</template>
