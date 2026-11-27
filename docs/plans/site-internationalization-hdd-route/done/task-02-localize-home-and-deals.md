# Task 02: Localize Home and HDD Content

**Objective:** Provide Thai and English copy for the home page and all user-facing HDD/SSD deal content.

**Dependencies:** Task 01.

**Files:**
- Modify `src/pages/HomePage.vue`.
- Modify `src/components/launchpad/ProductSection.vue`.
- Modify `src/components/deals/StorageDealsSection.vue` and `src/types/storageDeals.ts` only if localized content types need to be made explicit.
- Test locale rendering and deal loading/error/empty states.

**Steps:**
- [x] Move home-page headings, descriptions, CTA labels, and feature copy into Thai/English copy; localize product cards and actions.
- [x] Move deal headings, filters, sorting, loading/error/empty states, disclosure, and accessibility labels onto the shared locale; retain Thai highlights when present and use English as fallback.
- [x] Format generated dates using `th-TH` or `en-US`; keep language state independent from selected region and filters.
- [x] Validate fetched report data before rendering and accept only HTTPS store URLs; Vue interpolation remains escaped.
- [x] Validate locale/data helpers and production compilation.

**Validation evidence:** `bun test tests/useLocale.test.ts tests/storageDeals.test.ts` — 8 passed; `bun run build` — passed (`vue-tsc -b` and Vite production build, 1,811 modules).

**Acceptance criteria:** No home or HDD/SSD interface text remains stuck in English when Thai is selected, all deal controls remain usable in both locales, and changing language does not change the selected region or filters.
