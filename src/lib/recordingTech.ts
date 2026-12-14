import type { Locale } from '@/composables/useLocale'
import type { RecordingTech } from '@/types/storageDeals'

export interface RecordingTechMeta {
  badge: string
  tone: 'emerald' | 'amber' | 'orange' | 'slate'
  title: Record<Locale, string>
  description: Record<Locale, string>
}

const RECORDING_TECH_META: Record<Exclude<RecordingTech, 'Unknown'>, RecordingTechMeta> = {
  CMR: {
    badge: 'CMR',
    tone: 'emerald',
    title: {
      th: 'CMR (Conventional Magnetic Recording)',
      en: 'CMR (Conventional Magnetic Recording)',
    },
    description: {
      th: 'เขียนข้อมูลแบบแทร็กแยกไม่ซ้อนทับ ความเร็วเขียนต่อเนื่องเสถียร เหมาะกับ NAS, RAID และงานหนัก',
      en: 'Non-overlapping tracks deliver consistent sustained write speeds; recommended for NAS, RAID, and heavy workloads.',
    },
  },
  SMR: {
    badge: 'SMR',
    tone: 'amber',
    title: {
      th: 'SMR (Shingled Magnetic Recording)',
      en: 'SMR (Shingled Magnetic Recording)',
    },
    description: {
      th: 'เขียนข้อมูลซ้อนแทร็กเพื่อเพิ่มความจุ เขียนต่อเนื่องนาน ๆ อาจช้าลง เหมาะเก็บไฟล์/สำรองข้อมูล ไม่แนะนำใส่ RAID/NAS',
      en: 'Overlapping tracks pack higher capacity, but sustained writes can slow down; suited for archival/backup, not RAID/NAS.',
    },
  },
  TlcDram: {
    badge: 'TLC + DRAM',
    tone: 'orange',
    title: {
      th: 'TLC + DRAM Cache',
      en: 'TLC + DRAM Cache',
    },
    description: {
      th: 'หน่วยความจำ TLC ที่มีชิป DRAM แยก ช่วยให้เข้าถึงไฟล์และเขียนต่อเนื่องเร็วสม่ำเสมอ ทนทานกว่าแบบไม่มี DRAM',
      en: 'Triple-level cell NAND with dedicated DRAM cache for faster random I/O, steadier sustained writes, and better endurance.',
    },
  },
  TlcDramless: {
    badge: 'TLC DRAM-less',
    tone: 'slate',
    title: {
      th: 'TLC DRAM-less (HMB)',
      en: 'TLC DRAM-less (HMB)',
    },
    description: {
      th: 'หน่วยความจำ TLC ที่ไม่มีชิป DRAM แยก (ใช้ RAM เครื่องผ่าน HMB แทน) คุ้มค่าประหยัดงบ เหมาะใช้งานทั่วไป',
      en: 'Triple-level cell NAND without dedicated DRAM (uses system RAM via HMB); cost-effective for everyday use and storage.',
    },
  },
}

export function getRecordingTechMeta(tech: RecordingTech): RecordingTechMeta | null {
  if (tech === 'Unknown') return null
  return RECORDING_TECH_META[tech] ?? null
}
