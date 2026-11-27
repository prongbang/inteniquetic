# Task 04: Add Dedicated HDD Route

**Objective:** Make `/hdd` the dedicated entry point for HDD/SSD deal comparison and link to it from the site.

**Dependencies:** Tasks 01, 02, and 03.

**Files:**
- Modify `src/App.vue` and `src/lib/router.ts` only as needed for explicit route handling.
- Create `src/pages/HddPage.vue`.
- Modify `src/pages/HomePage.vue` and `src/components/ui/Shell.vue` for links and navigation.
- Keep `src/components/deals/StorageDealsSection.vue` as the single deal UI/data consumer.
- Test direct `/hdd` load, browser history, and the home-to-HDD flow.

**Steps:**
- [x] Add `/hdd` rendering `HddPage.vue`; preserve other known routes and the home fallback for unknown paths.
- [x] Reuse the localized `StorageDealsSection` on `HddPage.vue` and remove it from the home page.
- [x] Point the home CTA and shared navigation link to `/hdd` with localized labels.
- [x] Verify direct route refresh, home CTA navigation, browser back/forward, locale persistence, title and description.

**Validation evidence:** `bun run build` and `git diff --check` passed. Browser confirmed direct `/hdd` load and refresh, localized Thai title/description and offers, home CTA navigation, and back/forward between `/` and `/hdd`.

**Acceptance criteria:** `/hdd` loads the complete comparison directly and from the home page; the home page no longer duplicates the full deals interface; all existing routes continue to work.
