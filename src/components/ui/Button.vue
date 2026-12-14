<script setup lang="ts">
import { cva, type VariantProps } from 'class-variance-authority'
import type { Component } from 'vue'
import { cn } from '@/lib/utils'

const buttonVariants = cva(
  'inline-flex items-center gap-2 rounded-xl px-4 py-2 text-sm font-semibold transition-all duration-150 hover:-translate-y-0.5 active:translate-y-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 focus-visible:ring-offset-2 dark:focus-visible:ring-orange-500 dark:focus-visible:ring-offset-slate-950 disabled:pointer-events-none disabled:opacity-50',
  {
    variants: {
      variant: {
        primary:
          'bg-orange-700 text-white shadow-sm shadow-orange-700/20 hover:bg-orange-600 hover:shadow-md hover:shadow-orange-600/25 dark:bg-orange-600 dark:hover:bg-orange-500',
        secondary:
          'border border-slate-300/90 bg-white text-slate-800 shadow-xs hover:border-orange-400 hover:bg-orange-50/60 hover:text-orange-800 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:border-orange-500/60 dark:hover:bg-slate-800 dark:hover:text-orange-300',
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
