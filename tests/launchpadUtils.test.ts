import { describe, expect, test } from 'bun:test'
import { filterLinks } from '../src/lib/launchpad-utils'

describe('launchpad category search', () => {
  test('matches a localized category alias while preserving its links', () => {
    const links = [{ url: 'https://github.com/prongbang/ai-upscaler' }, { url: 'https://github.com/prongbang/gifphy' }]
    expect(filterLinks('Program', links, 'โปรแกรม', ['โปรแกรม'])).toEqual(links)
  })
})
