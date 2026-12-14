<script setup lang="ts">
defineProps<{ title: string; description: string }>()
</script>

<template>
  <section
    class="space-y-4 border-t border-slate-200/80 py-7 dark:border-slate-800/80"
  >
    <header>
      <h2 class="text-xl font-bold tracking-tight text-slate-900 dark:text-slate-100">{{ title }}</h2>
      <p class="mt-1 text-sm leading-6 text-slate-600 dark:text-slate-400">{{ description }}</p>
    </header>
    <slot />
  </section>
</template>
