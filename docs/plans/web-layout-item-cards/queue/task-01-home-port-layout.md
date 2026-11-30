# Task 01: Home and Developer Hub Layout/Cards

**Status:** queue

**Objective:** Apply the approved visual rules to Home and Developer Hub, including their product and project item collections.

**Read first:** `../../README.md`, `../../spec.md`, current worktree state, then this task.

**Dependencies:** None. The user must approve the spec and choose an execution method before source changes start.

**Files in scope:**
- `src/pages/HomePage.vue` — home hero/benefits/section rhythm.
- `src/pages/PortPage.vue` — intro, search/filter placement, and page section rhythm.
- `src/components/launchpad/ProductSection.vue` — product section header, grid, and product cards.
- `src/components/launchpad/ProjectCard.vue` — individual project item hierarchy.
- `src/components/launchpad/CategorySection.vue` — category header and project grid grouping.
- `src/components/launchpad/FilterBar.vue` — search and category filter grouping/styles only.
- `src/components/ui/Section.vue` — remove outer card styling only if needed to prevent nested section/card surfaces; preserve no-results rendering.
- `src/components/ui/Shell.vue` — responsive spacing only if the current header crowding blocks page hierarchy; do not change navigation or locale/theme actions.

**Files out of scope:** `src/style.css`, route/router logic, product data, locale strings, URL/action code, and all files not listed above. Any needed scope change requires an updated plan first.

**Inputs and outputs:** Consume the card anatomy and page order in `spec.md`. Produce a Home/Developer Hub implementation that Task 02 can visually match; do not add or export a shared runtime card API.

**Steps:**
- [ ] Inspect current diff for every in-scope file; preserve all existing user edits before changing classes/templates.
- [ ] Restyle the Home hero and sections using the existing warm background/orange accent; retain the existing section order.
- [ ] Restyle the ProductSection grid with a consistent bordered neutral card surface. Keep product name/category, summary, current highlights, and existing open/copy actions in the order specified by `spec.md`.
- [ ] Restyle ProjectCard and CategorySection so project cards use the same surface/spacing rules and the category wrapper does not create a card-inside-card effect.
- [ ] Restyle PortPage and FilterBar: compact neutral intro, search above filters, filters grouped directly before result sections; retain current order of products, highlights, and categories.
- [ ] Review Home and Port in Thai/English at 375px and 1280px. Check 320px and 768px for overflow and wrapped controls. Record exact states reviewed.

**Focused validation:** Inspect the browser states above and record route, locale, viewport, and screenshot evidence. Do not run the final build here; Task 03 owns the single integrated build. Do not add or run automated tests unless requested.

**Acceptance criteria:** Section headings visually attach to their item grids; product/project cards match the spec without becoming identical; primary titles and actions are readable; existing filters, links, and copy/open actions work unchanged; existing unrelated dirty edits remain intact.

**Security:** No trust boundary is intended to change. Preserve text interpolation, existing external destinations and `rel` attributes, navigation, and clipboard/open behavior. If action or URL code needs changing, stop and revise the security assessment.
