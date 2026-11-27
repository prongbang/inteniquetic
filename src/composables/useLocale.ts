import { readonly, ref } from 'vue'
import type { Ref } from 'vue'

export type Locale = 'th' | 'en'

export const LOCALE_STORAGE_KEY = 'inteniquetic.locale'

export interface LocaleStorage {
  getItem(key: string): string | null
  setItem(key: string, value: string): void
}

export interface LocaleController {
  locale: Readonly<Ref<Locale>>
  setLocale(locale: Locale): void
}

export function createLocaleController(
  storage: LocaleStorage | null,
  browserLanguage: string | null,
): LocaleController {
  let savedLocale: string | null = null
  try {
    savedLocale = storage?.getItem(LOCALE_STORAGE_KEY) ?? null
  } catch {
    // Storage can be disabled; the browser language remains a safe fallback.
  }

  const initialLocale: Locale =
    savedLocale === 'th' || savedLocale === 'en'
      ? savedLocale
      : browserLanguage?.toLowerCase().startsWith('th')
        ? 'th'
        : 'en'
  const locale = ref<Locale>(initialLocale)

  function setLocale(nextLocale: Locale) {
    if (nextLocale !== 'th' && nextLocale !== 'en') return

    locale.value = nextLocale
    try {
      storage?.setItem(LOCALE_STORAGE_KEY, nextLocale)
    } catch {
      // Keep the in-memory selection when persistence is unavailable.
    }
  }

  return { locale: readonly(locale), setLocale }
}

function getBrowserStorage(): LocaleStorage | null {
  try {
    return typeof window === 'undefined' ? null : window.localStorage
  } catch {
    return null
  }
}

const sharedLocaleController = createLocaleController(
  getBrowserStorage(),
  typeof navigator === 'undefined' ? null : navigator.language,
)

export function useLocale(): LocaleController {
  return sharedLocaleController
}
