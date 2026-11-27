# Task 03: Localize Developer Hub and Privacy

**Objective:** Complete Thai/English coverage for the remaining pages and shared document metadata.

**Dependencies:** Task 01.

**Files:**
- Modify `src/components/ui/Shell.vue`, `src/pages/PortPage.vue`, and its launchpad components/data (`src/components/launchpad/FilterBar.vue`, `ProjectCard.vue`, `HighlightSection.vue`, `CategorySection.vue`, and `src/data/categories.ts`).
- Modify `src/pages/PrivacyPage.vue`.
- Modify `index.html` and app metadata wiring in `src/App.vue` or a focused metadata helper.
- Test each page in both locales.

**Steps:**
- [x] Localize shared-shell navigation, footer, theme-control labels, and developer hub headings, filters, empty states, cards, badges, and actions while preserving technical names and URLs.
- [x] Add a Thai privacy-policy translation alongside the unchanged English policy.
- [x] Synchronize `<html lang>`, route title, and description for home, developer hub, privacy, and planned HDD routes.
- [x] Review English and Thai content on Port and Privacy in the browser.

**Validation evidence:** `bun run build` and `git diff --check` passed. Browser preview verified Thai/English navigation and copy on `/port` and `/privacy`; changing locale updated `document.documentElement.lang` and the route-specific title.

**Acceptance criteria:** Every visible site-owned string on the developer hub and privacy page is available in Thai and English; document language and route title match the active page and locale.
