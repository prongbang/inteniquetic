import { describe, expect, it } from 'bun:test'
import { getRecordingTechMeta } from '../src/lib/recordingTech'
import type { RecordingTech } from '../src/types/storageDeals'

describe('recording tech metadata', () => {
  const knownTechs: Exclude<RecordingTech, 'Unknown'>[] = ['CMR', 'SMR', 'TlcDram', 'TlcDramless']

  it('provides Thai and English tooltip explanations for CMR, SMR, TLC + DRAM, and TLC DRAM-less', () => {
    for (const tech of knownTechs) {
      const meta = getRecordingTechMeta(tech)
      expect(meta).not.toBeNull()
      expect(meta?.badge.length).toBeGreaterThan(0)
      expect(meta?.title.th.length).toBeGreaterThan(0)
      expect(meta?.title.en.length).toBeGreaterThan(0)
      expect(meta?.description.th.length).toBeGreaterThan(0)
      expect(meta?.description.en.length).toBeGreaterThan(0)
    }
  })

  it('returns null for Unknown recording tech', () => {
    expect(getRecordingTechMeta('Unknown')).toBeNull()
  })
})
