# Task 02: HDD Layout/Deal Cards

**Status:** queue

**Objective:** Apply the visual rules from Task 01 and `spec.md` to the Home HDD preview and dedicated HDD deals page.

**Read first:** `../../README.md`, `../../spec.md`, Task 01's final diff/visual evidence, current worktree state, then this task.

**Dependencies:** Task 01 must establish the visual card treatment first. The shared contract is visual only: neutral surface, thin border, consistent corner/padding/spacing, quiet metadata, and one primary action. No shared runtime component or API is introduced.

**Files in scope:**
- `src/pages/HddPage.vue` — route-level `h1` and concise page intro.
- `src/components/deals/StorageDealsSection.vue` — deal section hierarchy, spotlight cards, controls, results, and offer cards.
- `src/components/deals/HddTopDealsSection.vue` — Home top-deal cards and section heading.

**Files out of scope:** deal JSON/schema/validators, `src/lib/storageDeals.ts`, sorting/filter/region logic, analytics, affiliate URLs/tracking, localization copy, routes, `src/style.css`, and unlisted files. If a visual change requires one of these, stop and update the plan before coding.

**Inputs and outputs:** Reuse the visual rules from Task 01 and follow the exact HDD content priority in `spec.md`. Preserve the current `StorageOffer` inputs and all existing interactions.

**Steps:**
- [ ] Inspect Task 01's visual result and confirm it is still compatible with the approved spec.
- [ ] Keep one page-level `h1` in HddPage; demote or remove the nested competing headline in StorageDealsSection while retaining update/FX metadata.
- [ ] Order `/hdd` content as page intro, region context, spotlight deals, primary search/filter controls, result count/reset, and offer list.
- [ ] Restyle HddTopDealsSection and StorageDealsSection cards so model/capacity and price hierarchy follow `spec.md`; retain CMR/discount as quiet factual metadata and preserve existing CTA labels/actions.
- [ ] Review Home and `/hdd` in Thai/English at 375px and 1280px. Check 320px and 768px for overflow, clipped names, and price/action collisions. Record exact states reviewed.

**Focused validation:** Inspect the browser states above and manually verify filtering, sorting, region selection, and store CTA still behave as before. Record route, locale, viewport, and evidence. Do not run the final build here; Task 03 owns the single integrated build. Do not add or run automated tests unless requested.

**Acceptance criteria:** `/hdd` has one primary heading; users can scan model, capacity, local price, and price/TB in that order; Home and HDD deal cards feel related; no filter, ranking, region, validation, disclosure, or affiliate behavior changes.

**Security:** No trust boundary is intended to change. Preserve `isValidStorageDealsReport`, safe Vue text rendering, `rel="nofollow sponsored noopener noreferrer"`, and affiliate click tracking. Stop and request a focused `security-audit` review if any such behavior must change.
