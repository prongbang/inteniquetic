<script setup lang="ts">
import { watchEffect } from 'vue'
import Shell from '@/components/ui/Shell.vue'
import HomePage from '@/pages/HomePage.vue'
import PortPage from '@/pages/PortPage.vue'
import PrivacyPage from '@/pages/PrivacyPage.vue'
import HddPage from '@/pages/HddPage.vue'
import { useRoute } from '@/lib/router'
import { useLocale } from '@/composables/useLocale'
import { initAnalytics, trackPageView } from '@/lib/analytics'

const path = useRoute()
const { locale } = useLocale()

initAnalytics()

const pageMetadata = {
  en: {
    '/': ['AI Upscaler · INTENIQUETIC', 'AI Upscaler by INTENIQUETIC — upscale images and video with AI, 2x to 4x, in seconds.'],
    '/port': ['Developer Hub · INTENIQUETIC', 'Explore projects, developer tools, and libraries by INTENIQUETIC.'],
    '/privacy': ['Privacy Policy · INTENIQUETIC', 'Learn how INTENIQUETIC handles information across its website and products.'],
    '/hdd': ['HDD & SSD Deals · INTENIQUETIC', 'Compare HDD and SSD deals across stores and regions.'],
  },
  th: {
    '/': ['AI Upscaler · INTENIQUETIC', 'AI Upscaler จาก INTENIQUETIC ขยายภาพและวิดีโอด้วย AI ได้ 2x ถึง 4x ในไม่กี่วินาที'],
    '/port': ['คลังโปรเจกต์ · INTENIQUETIC', 'สำรวจโปรเจกต์ เครื่องมือสำหรับนักพัฒนา และไลบรารีจาก INTENIQUETIC'],
    '/privacy': ['นโยบายความเป็นส่วนตัว · INTENIQUETIC', 'อ่านวิธีที่ INTENIQUETIC จัดการข้อมูลบนเว็บไซต์และผลิตภัณฑ์'],
    '/hdd': ['ดีล HDD และ SSD · INTENIQUETIC', 'เปรียบเทียบดีล HDD และ SSD จากร้านค้าและภูมิภาคต่าง ๆ'],
  },
} as const

watchEffect(() => {
  const knownPath = path.value in pageMetadata.en ? path.value as keyof typeof pageMetadata.en : '/'
  const [title, description] = pageMetadata[locale.value][knownPath]
  document.documentElement.lang = locale.value
  document.title = title
  document.querySelector('meta[name="description"]')?.setAttribute('content', description)
  trackPageView(path.value, title)
})
</script>

<template>
  <Shell>
    <PrivacyPage v-if="path === '/privacy'" />
    <PortPage v-else-if="path === '/port'" />
    <HddPage v-else-if="path === '/hdd'" />
    <HomePage v-else />
  </Shell>
</template>
