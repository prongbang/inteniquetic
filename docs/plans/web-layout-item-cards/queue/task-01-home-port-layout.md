# Task 01: Home and Developer Hub Layout/Cards

**Status:** in progress

**Objective:** Apply the approved visual rules to Home and Developer Hub, including their product and project item collections.

**Read first:** `../../README.md`, `../../spec.md`, current worktree state, then this task.

**Dependencies:** None. The user approved the editorial spec and subagent-driven execution earlier.

**Files in scope:**
- `src/pages/HomePage.vue` — home hero/benefits/section rhythm.
- `src/pages/PortPage.vue` — intro, search/filter placement, and page section rhythm.
- `src/components/launchpad/ProductSection.vue` — product section header, grid, and product cards.
- `src/components/launchpad/ProjectCard.vue` — individual project item hierarchy.
- `src/components/launchpad/CategorySection.vue` — category header and project grid grouping.
- `src/components/launchpad/FilterBar.vue` — search and category filter grouping/styles only.
- `src/components/ui/SearchInput.vue` — focus and surface styling used by the project filter.
- `src/components/launchpad/HighlightSection.vue` — featured project card hierarchy and surfaces.
- `src/components/ui/Section.vue` — remove outer card styling only if needed to prevent nested section/card surfaces; preserve no-results rendering.
- `src/components/ui/Shell.vue` — adjust shared navigation layout and hierarchy for desktop/mobile; preserve every route, support destination, locale, and theme action.

**Files out of scope:** `src/style.css`, route/router logic, product data, locale strings, URL/action code, and all files not listed above. Any needed scope change requires an updated plan first.

**Inputs and outputs:** Consume the card anatomy and page order in `spec.md`. Produce a Home/Developer Hub implementation that Task 02 can visually match; do not add or export a shared runtime card API.

**Steps:**
- [x] Inspect current diff for every in-scope file; preserve all existing user edits before changing classes/templates.
- [x] Restyle the Home hero and sections using the existing warm background/orange accent; retain the existing section order.
- [x] Restyle the ProductSection grid with a consistent bordered neutral card surface. Keep product name/category, summary, current highlights, and existing open/copy actions in the order specified by `spec.md`.
- [x] Restyle ProjectCard and CategorySection so project cards use the same surface/spacing rules and the category wrapper does not create a card-inside-card effect.
- [x] Restyle PortPage: compact neutral intro, featured products/highlights first, then project filters directly before category results; retain existing filter semantics.
- [x] Clarify the scope of search/filter results so fixed product/highlight sections do not appear to contradict the category empty state; preserve existing filter semantics.
- [ ] Complete the exact Home/Port Thai+English screenshot matrix at 375px and 1280px; current evidence includes screenshots on both routes/locales, but not every combination. The 320px, 414px, 768px overflow checks were measured across all four routes with no horizontal overflow.

**Visual evidence recorded:** CUA screenshots inspected on Home and Port at desktop in English and Thai, Home and Port in English in both light and dark themes, and Port at mobile in English. Home at mobile and Port in Thai at mobile remain unchecked. Port GO filter selected and showed 28 links; a no-match search showed the empty state. Screenshots were inspected live and not exported to files. Remaining gap: full Home/Port locale × viewport screenshot matrix.

**Focused validation:** Inspect the browser states above and record route, locale, viewport, and screenshot evidence. Do not run the final build here; Task 04 owns the single integrated build. Do not add or run automated tests unless requested.

**Acceptance criteria:** Section headings visually attach to their item grids; product/project cards match the spec without becoming identical; primary titles and actions are readable; existing filters, links, and copy/open actions work unchanged; existing unrelated dirty edits remain intact.

**Security:** No trust boundary is intended to change. Preserve text interpolation, existing external destinations and `rel` attributes, navigation, and clipboard/open behavior. If action or URL code needs changing, stop and revise the security assessment.
