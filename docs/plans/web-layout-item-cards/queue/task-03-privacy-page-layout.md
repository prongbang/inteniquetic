# Task 03: Privacy Page Layout

**Status:** in progress

**Objective:** Make the Privacy route comfortable to read as a long document while matching the site's shared editorial visual language.

**Read first:** `../../README.md`, `../../spec.md`, current `src/pages/PrivacyPage.vue`, then this task.

**Dependencies:** Task 01 establishes the shared typography, surface, and spacing treatment.

**Files in scope:**
- `src/pages/PrivacyPage.vue` — document width, heading hierarchy, section separators, contact block, and readable body typography.

**Files out of scope:** privacy-policy wording/claims, locale strings, routes, links/destinations, analytics, data collection behavior, `src/style.css`, and unlisted files.

**Steps:**
- [x] Replace the repeated elevated card stack with one calm document flow and clear section headings/dividers.
- [x] Increase long-form body text to a comfortable reading size and line-height in Thai and English.
- [x] Keep the page title, last-updated date, section order, contact details, and all policy text unchanged.
- [ ] Complete the exact `/privacy` Thai+English screenshot matrix at 375px and 1280px. Current evidence includes Thai/English desktop and English mobile; 320px, 414px, and 768px overflow checks passed across all routes.

**Visual evidence recorded:** `/privacy` screenshot inspected live in English at desktop in dark and light themes, English mobile, and Thai desktop. Thai mobile remains unchecked. Policy text remained unchanged in the source diff. Screenshots were not exported to files. Remaining gap: full locale × viewport screenshot matrix.

**Focused validation:** Compare the existing localized policy text before and after the visual edit. Do not add or run automated tests; Task 04 owns the integrated build and full route review.

**Acceptance criteria:** `/privacy` reads as one structured policy document, body text remains readable at mobile and desktop sizes, and every localized statement and claim is unchanged.

## Security

No trust boundary is intended to change: this task only changes static page layout and typography. Preserve policy text, Vue text interpolation, contact links, and route behavior; do not add scripts, trackers, destinations, or data handling.
