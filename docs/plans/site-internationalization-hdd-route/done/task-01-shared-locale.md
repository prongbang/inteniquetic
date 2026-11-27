# Task 01: Shared Locale State and Selector

**Objective:** Establish one app-wide Thai/English preference used by the shell and every page.

**Dependencies:** None.

**Files:**
- Create `src/composables/useLocale.ts` (or the repository's equivalent locale module).
- Modify `src/components/ui/Shell.vue`.
- Test the locale module and shell language control.

**Steps:**
- [x] Define `Locale = 'th' | 'en'`, a shared reactive locale, `setLocale(locale: Locale)`, and a safe initializer. Prefer a valid saved choice; otherwise use Thai when `navigator.language` starts with `th`, and English for all other values.
- [x] Persist explicit changes under `inteniquetic.locale`. Ignore unavailable storage and reject any saved value outside `th`/`en`.
- [x] Add an accessible language selector to the global shell. Task 02 will remove page-local language ownership from HDD UI while integrating it.
- [x] Test default selection, saved selection, invalid saved values, persistence, and shared shell language state on another route.

**Acceptance criteria:** The same selected locale is available throughout the app, survives reloads, supports keyboard/accessibility state, and cannot be set to an unsupported locale by malformed storage.

## Validation evidence

- `bun test tests/useLocale.test.ts` — 5 passed, 0 failed.
- `bun run build` — `vue-tsc -b` and Vite production build passed.
- Browser check — language selector exposed Thai/English controls; selecting Thai persisted across reload and remained selected at `/port`.
