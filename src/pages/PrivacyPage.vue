<script setup lang="ts">
import { computed } from 'vue'
import { Mail, ShieldCheck } from '@lucide/vue'
import { useLocale } from '@/composables/useLocale'

const { locale } = useLocale()

const content = computed(() =>
  locale.value === 'th'
    ? {
        legal: 'ข้อกฎหมาย', title: 'นโยบายความเป็นส่วนตัว', updated: 'ปรับปรุงล่าสุด: 2 สิงหาคม 2026',
        intro: 'นโยบายนี้อธิบายข้อมูลที่ INTENIQUETIC ("เรา") เก็บรวบรวมผ่านเว็บไซต์และผลิตภัณฑ์ของเรา (รวมถึง AI Upscaler, Tools Pro X และ PDF Pro X) รวมถึงวิธีที่เราใช้ข้อมูลดังกล่าว',
        sections: [
          { title: '1. ข้อมูลที่เราเก็บรวบรวม', body: ['เว็บไซต์นี้ไม่ต้องใช้บัญชี เราอาจใช้ Google Analytics 4 (GA4) เพื่อวัดภาพรวมการเข้าชมและสถิติการคลิกลิงก์สินค้าเท่านั้น โดยไม่ใช้ตัวติดตามโฆษณา', 'การตั้งค่าธีม (สว่างหรือมืด) จัดเก็บไว้เฉพาะใน localStorage ของเบราว์เซอร์ และจะไม่ส่งไปยังเซิร์ฟเวอร์ของเรา', 'หากคุณส่งอีเมลถึงเรา เราจะได้รับที่อยู่อีเมลและข้อมูลที่คุณระบุในข้อความ', 'หากคุณสมัครแพ็กเกจแบบชำระเงิน Stripe จะเป็นผู้จัดการการชำระเงินทั้งหมด เราได้รับชื่อ อีเมล และสถานะการชำระเงินจาก Stripe แต่จะไม่เห็นหรือจัดเก็บหมายเลขบัตรเต็มของคุณ'] },
          { title: '2. คุกกี้และการติดตาม', body: ['เราไม่ใช้คุกกี้เพื่อยิงโฆษณา หากเปิดใช้งาน Google Analytics 4 ระบบอาจใช้คุกกี้หรือตัวระบุแบบรวมเพื่อวัดจำนวนผู้เข้าชมหน้าเว็บและประสิทธิภาพลิงก์สินค้าเท่านั้น'] },
          { title: '3. วิธีใช้ข้อมูล', body: ['ตอบคำถามและคำขอรับความช่วยเหลือของคุณ', 'ให้บริการ ดูแล และปรับปรุง AI Upscaler และเครื่องมืออื่น ๆ ของเรา', 'ดำเนินการชำระเงิน ส่งใบเสร็จ และป้องกันการฉ้อโกง', 'ปฏิบัติตามข้อกำหนดทางกฎหมาย'] },
          { title: '4. บริการจากบุคคลที่สาม', body: ['การชำระเงิน: Stripe (stripe.com/privacy) ดำเนินการชำระเงินทั้งหมดแทนเรา', 'เครื่องมือสาธิตให้บริการผ่าน GitHub Pages ส่วน Tools Pro X (Android) และ PDF Pro X เผยแพร่ผ่าน Google Play และ Tools Pro X (iOS/macOS) เผยแพร่ผ่าน App Store โดยแต่ละบริการอยู่ภายใต้นโยบายความเป็นส่วนตัวของผู้ให้บริการนั้น'] },
          { title: '5. การเก็บรักษาและความปลอดภัยของข้อมูล', body: ['เราเก็บข้อมูลเท่าที่จำเป็นต่อวัตถุประสงค์ข้างต้น และใช้มาตรการทางเทคนิคที่เหมาะสมเพื่อปกป้องข้อมูล อย่างไรก็ตาม ไม่มีวิธีส่งหรือจัดเก็บข้อมูลใดที่ปลอดภัยสมบูรณ์ 100%'] },
          { title: '6. สิทธิของคุณ', body: ['คุณสามารถขอเข้าถึง แก้ไข หรือลบข้อมูลส่วนบุคคลที่เราเก็บไว้ได้ โดยส่งอีเมลถึงเราตามที่อยู่ด้านล่าง'] },
          { title: '7. ความเป็นส่วนตัวของเด็ก', body: ['บริการของเราไม่ได้ออกแบบมาสำหรับเด็กอายุต่ำกว่า 13 ปี และเราไม่เก็บข้อมูลของเด็กดังกล่าวโดยเจตนา'] },
          { title: '8. การเปลี่ยนแปลงนโยบาย', body: ['เราอาจปรับปรุงนโยบายนี้เป็นครั้งคราว วันที่ด้านล่างแสดงวันที่แก้ไขล่าสุด'] },
        ],
        contactTitle: '9. ติดต่อเรา', contact: 'หากมีคำถามเกี่ยวกับนโยบายนี้หรือข้อมูลของคุณ โปรดส่งอีเมลถึง',
      }
    : {
        legal: 'Legal', title: 'Privacy Policy', updated: 'Last updated: August 2, 2026',
        intro: 'This policy explains what information INTENIQUETIC ("we", "us") collects through this website and our products (including AI Upscaler, Tools Pro X, and PDF Pro X), and how we use it.',
        sections: [
          { title: '1. Information we collect', body: ['This website does not require an account. When enabled, we use Google Analytics 4 (GA4) solely to measure aggregate page views and product link clicks, without advertising trackers.', 'Theme preference (light or dark) is stored only in your browser’s localStorage and never sent to our servers.', 'If you email us, we receive your email address and whatever you include in your message.', 'If you subscribe to a paid plan, payment is handled entirely by Stripe. We receive your name, email, and payment status from Stripe — we never see or store your full card number.'] },
          { title: '2. Cookies & tracking', body: ['We do not use advertising cookies. When Google Analytics 4 is active, it may use analytics cookies or aggregated identifiers strictly to understand traffic and deal clicks.'] },
          { title: '3. How we use information', body: ['To respond to your questions and support requests.', 'To provide, maintain, and improve AI Upscaler and our other tools.', 'To process payments, send receipts, and prevent fraud.', 'To comply with legal obligations.'] },
          { title: '4. Third-party services', body: ['Payments: Stripe (stripe.com/privacy) processes all payments on our behalf.', 'Demo tools are hosted on GitHub Pages; Tools Pro X (Android) and PDF Pro X are distributed via Google Play, and Tools Pro X (iOS/macOS) is distributed via the App Store. Each is governed by its own provider’s privacy policy.'] },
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
  <main class="mx-auto w-full max-w-4xl px-5 py-10 sm:px-8 sm:py-12 lg:px-10">
    <article class="overflow-hidden rounded-3xl border border-slate-200/90 bg-white shadow-sm dark:border-slate-800 dark:bg-slate-900">
      <header class="border-b border-slate-200/80 bg-gradient-to-br from-indigo-50/90 via-white to-slate-50/80 px-6 py-8 sm:px-10 sm:py-10 dark:border-slate-800 dark:from-indigo-950/40 dark:via-slate-900 dark:to-slate-950/90">
        <p class="inline-flex items-center gap-1.5 rounded-full border border-indigo-200/80 bg-indigo-100/75 px-3 py-1 text-xs font-bold tracking-[0.16em] text-indigo-700 dark:border-indigo-500/30 dark:bg-indigo-500/15 dark:text-indigo-300">
          <ShieldCheck :size="13" />
          {{ content.legal }}
        </p>
        <h1 class="mt-4 text-3xl font-semibold tracking-tight text-slate-950 dark:text-white sm:text-4xl">{{ content.title }}</h1>
        <p class="mt-2.5 text-sm font-medium tabular-nums text-slate-500 dark:text-slate-400">{{ content.updated }}</p>
        <p class="mt-5 max-w-3xl text-base leading-7 text-slate-600 dark:text-slate-300">{{ content.intro }}</p>
      </header>

      <div class="divide-y divide-slate-200/80 px-6 sm:px-10 dark:divide-slate-800">
        <section v-for="section in content.sections" :key="section.title" class="py-6 sm:py-7">
          <h2 class="flex items-center gap-3 text-lg font-semibold tracking-tight text-slate-900 dark:text-slate-100">
            <span class="h-4 w-1 shrink-0 rounded-full bg-[#4f46e5] dark:bg-indigo-400" aria-hidden="true"></span>
            {{ section.title }}
          </h2>
          <div class="mt-3 space-y-3 pl-4">
            <p v-for="line in section.body" :key="line" class="text-base leading-7 text-slate-600 dark:text-slate-300">{{ line }}</p>
          </div>
        </section>
      </div>

      <section class="border-t border-indigo-200/70 bg-gradient-to-br from-indigo-50/75 via-white to-slate-50/80 px-6 py-7 sm:px-10 dark:border-indigo-900/50 dark:from-indigo-950/30 dark:via-slate-900 dark:to-slate-900">
        <div class="flex flex-col gap-5 rounded-2xl border border-indigo-200/80 bg-white/90 p-5 shadow-xs sm:flex-row sm:items-center sm:justify-between sm:p-6 dark:border-indigo-500/25 dark:bg-slate-950/60">
          <div class="flex items-start gap-4">
            <div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-indigo-100 text-indigo-700 ring-1 ring-indigo-200/70 dark:bg-indigo-500/15 dark:text-indigo-300 dark:ring-indigo-500/25">
              <Mail :size="20" />
            </div>
            <div>
              <h2 class="text-lg font-semibold tracking-tight text-slate-900 dark:text-slate-100">{{ content.contactTitle }}</h2>
              <p class="mt-1 text-sm leading-6 text-slate-600 dark:text-slate-300">{{ content.contact }}</p>
            </div>
          </div>
          <a
            href="mailto:info@inteniquetic.com"
            class="inline-flex min-h-11 shrink-0 items-center justify-center gap-2 rounded-xl bg-[#4f46e5] px-4 text-sm font-semibold text-white shadow-sm shadow-indigo-600/20 transition-all hover:-translate-y-0.5 hover:bg-indigo-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#4f46e5] focus-visible:ring-offset-2 dark:bg-indigo-500 dark:hover:bg-indigo-400 dark:focus-visible:ring-offset-slate-950"
          >
            <Mail :size="15" />
            info@inteniquetic.com
          </a>
        </div>
      </section>
    </article>
  </main>
</template>
