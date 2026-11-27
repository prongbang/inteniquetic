<script setup lang="ts">
import { computed } from 'vue'
import { useLocale } from '@/composables/useLocale'

const { locale } = useLocale()

const content = computed(() =>
  locale.value === 'th'
    ? {
        legal: 'ข้อกฎหมาย', title: 'นโยบายความเป็นส่วนตัว', updated: 'ปรับปรุงล่าสุด: 2 สิงหาคม 2026',
        intro: 'นโยบายนี้อธิบายข้อมูลที่ INTENIQUETIC ("เรา") เก็บรวบรวมผ่านเว็บไซต์และผลิตภัณฑ์ของเรา (รวมถึง AI Upscaler, Tools และ PDF Pro X) รวมถึงวิธีที่เราใช้ข้อมูลดังกล่าว',
        sections: [
          { title: '1. ข้อมูลที่เราเก็บรวบรวม', body: ['เว็บไซต์นี้ไม่ต้องใช้บัญชี เราอาจใช้ Google Analytics 4 (GA4) เพื่อวัดภาพรวมการเข้าชมและสถิติการคลิกลิงก์สินค้าเท่านั้น โดยไม่ใช้ตัวติดตามโฆษณา', 'การตั้งค่าธีม (สว่างหรือมืด) จัดเก็บไว้เฉพาะใน localStorage ของเบราว์เซอร์ และจะไม่ส่งไปยังเซิร์ฟเวอร์ของเรา', 'หากคุณส่งอีเมลถึงเรา เราจะได้รับที่อยู่อีเมลและข้อมูลที่คุณระบุในข้อความ', 'หากคุณสมัครแพ็กเกจแบบชำระเงิน Stripe จะเป็นผู้จัดการการชำระเงินทั้งหมด เราได้รับชื่อ อีเมล และสถานะการชำระเงินจาก Stripe แต่จะไม่เห็นหรือจัดเก็บหมายเลขบัตรเต็มของคุณ'] },
          { title: '2. คุกกี้และการติดตาม', body: ['เราไม่ใช้คุกกี้เพื่อยิงโฆษณา หากเปิดใช้งาน Google Analytics 4 ระบบอาจใช้คุกกี้หรือตัวระบุแบบรวมเพื่อวัดจำนวนผู้เข้าชมหน้าเว็บและประสิทธิภาพลิงก์ Affiliate เท่านั้น'] },
          { title: '3. วิธีใช้ข้อมูล', body: ['ตอบคำถามและคำขอรับความช่วยเหลือของคุณ', 'ให้บริการ ดูแล และปรับปรุง AI Upscaler และเครื่องมืออื่น ๆ ของเรา', 'ดำเนินการชำระเงิน ส่งใบเสร็จ และป้องกันการฉ้อโกง', 'ปฏิบัติตามข้อกำหนดทางกฎหมาย'] },
          { title: '4. บริการจากบุคคลที่สาม', body: ['การชำระเงิน: Stripe (stripe.com/privacy) ดำเนินการชำระเงินทั้งหมดแทนเรา', 'เครื่องมือสาธิตให้บริการผ่าน GitHub Pages ส่วน Tools และ PDF Pro X เผยแพร่ผ่าน Google Play โดยแต่ละบริการอยู่ภายใต้นโยบายความเป็นส่วนตัวของผู้ให้บริการนั้น'] },
          { title: '5. การเก็บรักษาและความปลอดภัยของข้อมูล', body: ['เราเก็บข้อมูลเท่าที่จำเป็นต่อวัตถุประสงค์ข้างต้น และใช้มาตรการทางเทคนิคที่เหมาะสมเพื่อปกป้องข้อมูล อย่างไรก็ตาม ไม่มีวิธีส่งหรือจัดเก็บข้อมูลใดที่ปลอดภัยสมบูรณ์ 100%'] },
          { title: '6. สิทธิของคุณ', body: ['คุณสามารถขอเข้าถึง แก้ไข หรือลบข้อมูลส่วนบุคคลที่เราเก็บไว้ได้ โดยส่งอีเมลถึงเราตามที่อยู่ด้านล่าง'] },
          { title: '7. ความเป็นส่วนตัวของเด็ก', body: ['บริการของเราไม่ได้ออกแบบมาสำหรับเด็กอายุต่ำกว่า 13 ปี และเราไม่เก็บข้อมูลของเด็กดังกล่าวโดยเจตนา'] },
          { title: '8. การเปลี่ยนแปลงนโยบาย', body: ['เราอาจปรับปรุงนโยบายนี้เป็นครั้งคราว วันที่ด้านล่างแสดงวันที่แก้ไขล่าสุด'] },
        ],
        contactTitle: '9. ติดต่อเรา', contact: 'หากมีคำถามเกี่ยวกับนโยบายนี้หรือข้อมูลของคุณ โปรดส่งอีเมลถึง',
      }
    : {
        legal: 'Legal', title: 'Privacy Policy', updated: 'Last updated: August 2, 2026',
        intro: 'This policy explains what information INTENIQUETIC ("we", "us") collects through this website and our products (including AI Upscaler, Tools, and PDF Pro X), and how we use it.',
        sections: [
          { title: '1. Information we collect', body: ['This website does not require an account. When enabled, we use Google Analytics 4 (GA4) solely to measure aggregate page views and affiliate link clicks, without advertising trackers.', 'Theme preference (light or dark) is stored only in your browser’s localStorage and never sent to our servers.', 'If you email us, we receive your email address and whatever you include in your message.', 'If you subscribe to a paid plan, payment is handled entirely by Stripe. We receive your name, email, and payment status from Stripe — we never see or store your full card number.'] },
          { title: '2. Cookies & tracking', body: ['We do not use advertising cookies. When Google Analytics 4 is active, it may use analytics cookies or aggregated identifiers strictly to understand traffic and affiliate deal clicks.'] },
          { title: '3. How we use information', body: ['To respond to your questions and support requests.', 'To provide, maintain, and improve AI Upscaler and our other tools.', 'To process payments, send receipts, and prevent fraud.', 'To comply with legal obligations.'] },
          { title: '4. Third-party services', body: ['Payments: Stripe (stripe.com/privacy) processes all payments on our behalf.', 'Demo tools are hosted on GitHub Pages; Tools and PDF Pro X are distributed via Google Play. Each is governed by its own provider’s privacy policy.'] },
          { title: '5. Data retention & security', body: ['We keep information only as long as needed for the purposes above, and use reasonable technical measures to protect it. No method of transmission or storage is 100% secure.'] },
          { title: '6. Your rights', body: ['You can ask us to access, correct, or delete personal information we hold about you by emailing us at the address below.'] },
          { title: '7. Children’s privacy', body: ['Our services are not directed at children under 13, and we do not knowingly collect their information.'] },
          { title: '8. Changes to this policy', body: ['We may update this policy from time to time. The date below reflects the latest revision.'] },
        ],
        contactTitle: '9. Contact us', contact: 'Questions about this policy or your data? Email',
      },
)
</script>

<template>
  <main class="hide-scrollbar mx-auto flex w-full max-w-3xl flex-col gap-6 overflow-y-auto px-4 py-8 sm:px-6 lg:px-8">
    <header class="rounded-3xl border border-slate-200/80 bg-white/85 p-6 shadow-[0_12px_40px_-20px_rgba(15,23,42,0.35)] backdrop-blur dark:border-slate-800/80 dark:bg-slate-900/75 sm:p-8">
      <p class="text-xs font-semibold uppercase tracking-[0.24em] text-cyan-700 dark:text-cyan-300">{{ content.legal }}</p>
      <h1 class="mt-1 text-3xl font-extrabold tracking-tight text-slate-950 dark:text-white">{{ content.title }}</h1>
      <p class="mt-2 text-sm text-slate-500 dark:text-slate-400">{{ content.updated }}</p>
      <p class="mt-4 text-sm leading-6 text-slate-600 dark:text-slate-300">{{ content.intro }}</p>
    </header>
    <section v-for="section in content.sections" :key="section.title" class="rounded-3xl border border-slate-200/80 bg-white/85 p-6 shadow-[0_12px_40px_-20px_rgba(15,23,42,0.35)] backdrop-blur dark:border-slate-800/80 dark:bg-slate-900/75">
      <h2 class="text-lg font-bold text-slate-900 dark:text-slate-100">{{ section.title }}</h2>
      <ul class="mt-3 space-y-2"><li v-for="line in section.body" :key="line" class="text-sm leading-6 text-slate-600 dark:text-slate-300">{{ line }}</li></ul>
    </section>
    <section class="rounded-3xl border border-cyan-200/70 bg-gradient-to-br from-cyan-50 via-white to-slate-50 p-6 shadow-[0_12px_40px_-20px_rgba(8,145,178,0.35)] dark:border-cyan-900/70 dark:from-slate-950 dark:via-slate-900 dark:to-cyan-950/40">
      <h2 class="text-lg font-bold text-slate-900 dark:text-slate-100">{{ content.contactTitle }}</h2>
      <p class="mt-2 text-sm leading-6 text-slate-600 dark:text-slate-300">{{ content.contact }} <a href="mailto:dev.prongbang@gmail.com" class="font-semibold text-cyan-700 underline dark:text-cyan-300">dev.prongbang@gmail.com</a>.</p>
    </section>
  </main>
</template>
