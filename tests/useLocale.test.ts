import { describe, expect, test } from 'bun:test'
import { createLocaleController, LOCALE_STORAGE_KEY } from '../src/composables/useLocale'

class MemoryStorage {
  readonly values = new Map<string, string>()

  getItem(key: string) {
    return this.values.get(key) ?? null
  }

  setItem(key: string, value: string) {
    this.values.set(key, value)
  }
}

describe('shared locale preference', () => {
  test('uses a valid saved locale before the browser language', () => {
    const storage = new MemoryStorage()
    storage.setItem(LOCALE_STORAGE_KEY, 'th')

    const controller = createLocaleController(storage, 'en-US')

    expect(controller.locale.value).toBe('th')
  })

  test('defaults to Thai when the browser language starts with th', () => {
    const controller = createLocaleController(new MemoryStorage(), 'th-TH')

    expect(controller.locale.value).toBe('th')
  })

  test('defaults to English for unsupported saved and browser locales', () => {
    const storage = new MemoryStorage()
    storage.setItem(LOCALE_STORAGE_KEY, 'ja')

    const controller = createLocaleController(storage, 'de-DE')

    expect(controller.locale.value).toBe('en')
  })

  test('updates the shared reactive locale and persists explicit changes', () => {
    const storage = new MemoryStorage()
    const controller = createLocaleController(storage, 'en-US')

    controller.setLocale('th')

    expect(controller.locale.value).toBe('th')
    expect(storage.getItem(LOCALE_STORAGE_KEY)).toBe('th')
  })

  test('keeps the in-memory locale usable when storage throws', () => {
    const storage = {
      getItem() {
        throw new Error('storage unavailable')
      },
      setItem() {
        throw new Error('storage unavailable')
      },
    }
    const controller = createLocaleController(storage, 'th-TH')

    controller.setLocale('en')

    expect(controller.locale.value).toBe('en')
  })
})
