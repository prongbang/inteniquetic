# Task 06: Show Top HDD Deals on Home

**Objective:** Add a localized home-page section with four distinct, in-stock HDD models and a clear link to `/hdd`.

**Files:** Create `src/components/deals/HddTopDealsSection.vue`; modify `src/pages/HomePage.vue`.

**Steps:**
- [x] Load `/data/hdd-deals.json` and reuse the shared report validator.
- [x] Rank in-stock HDD offers by lowest USD per TB; keep the best-priced offer for each distinct model and show up to four.
- [x] Localize the heading, price labels, loading/error/empty copy, and “view all” action using the shared locale.
- [x] Render the section on Home and link its primary action to `/hdd`.
- [ ] Check the home page in Thai and English at desktop and mobile widths.

**Current evidence:** English home page was opened in the browser; it showed four distinct HDD models and the “View all HDD deals” link to `/hdd`. Thai and mobile-width UI checks remain pending. No tests or build were run for this task.

**Security:** The JSON report is an untrusted input boundary; validate its full shape and HTTPS offer URLs before rendering. Keep offer text escaped through Vue interpolation and use safe new-tab link attributes.

**Acceptance criteria:** The home page shows up to four distinct in-stock HDD models with localized UI, safe store links, and a working button to view all deals at `/hdd`.
