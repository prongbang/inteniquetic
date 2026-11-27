# Website Internationalization and HDD Route

> **For agentic workers:** Use `superpowers:executing-plans` to implement this plan task by task. Move each task file through `queue/`, `active/`, and `done/` as its acceptance criteria are met.

**Goal:** Provide consistent Thai and English across the website and move HDD/SSD deals to a dedicated `/hdd` page.

**Architecture:** Add one shared, typed locale preference and selector, then use localized copy across the existing pages. Reuse the current HDD deal component on `/hdd` and link to it from the home page.

**Tech stack:** Vue 3, TypeScript, Vite, existing custom history router; no new dependency planned.

**Spec:** User request in this conversation: support Thai and English across the full website and provide a dedicated HDD page at `/hdd`.

## Global Constraints

- Support Thai (`th`) and English (`en`); default to a valid saved preference, then browser language (`th` when browser language starts with `th`, otherwise `en`).
- Keep region detection independent of language selection and do not change deal attribution behavior.
- Keep existing Vue/Vite/custom-router stack; avoid adding a dependency for the two supported locales.
- Preserve direct loading of `/`, `/port`, `/privacy`, and `/hdd`.

## Review Focus

- Invalid or unavailable localStorage: reject unsupported locale values and use the deterministic browser fallback (Task 01 tests).
- Missing Thai deal copy: use the existing English fallback without blank card text (Task 02 tests).
- Deal JSON with malformed records or non-HTTPS links: reject unsafe entries without rendering unsafe navigation (Tasks 02 and 05 tests/review).
- Direct refresh, browser back/forward, and unknown routes: `/hdd` resolves reliably and unknown paths stay within the known-page fallback (Task 04 tests).
- Long Thai labels on narrow screens and locale changes after filtering: keep controls readable and preserve region/filter state (Tasks 02 and 05 browser checks).

**Status:** Tasks 01–04 are complete; Task 05 validation and Task 06 are in progress.

| ID | Task | Status | Depends on |
|---|---|---|---|
| 01 | [Shared locale state and selector](done/task-01-shared-locale.md) | done | — |
| 02 | [Localize home and HDD content](done/task-02-localize-home-and-deals.md) | done | 01 |
| 03 | [Localize developer hub and privacy](done/task-03-localize-other-pages.md) | done | 01 |
| 04 | [Add dedicated HDD route](done/task-04-hdd-route.md) | done | 01, 02, 03 |
| 05 | [Validation and security review](active/task-05-validation.md) | in progress | 02, 03, 04 |
| 06 | [Show top HDD deals on home](active/task-06-home-top-hdd-deals.md) | in progress | 01, 02, 04 |

## Security

- **Local storage preference:** Treat the saved locale as untrusted input; accept only `th` or `en`, otherwise use the browser-language fallback.
- **Fetched HDD deal JSON and outbound store links:** Malformed data and unsafe URL schemes can affect rendered content or navigation; retain Vue text interpolation, validate the loaded report shape and allow only HTTPS offer URLs before rendering links.
- **Client-side routes:** User-controlled paths must resolve only to known pages; preserve the existing fallback behavior and render the home page for unknown paths without interpreting path content as HTML.
- **Focused security review:** Task 05 includes a focused `security-audit` review of the implementation diff before completion.
- **Home HDD deal cards:** Reuse the report validator from Task 02 and only render store links for validated HTTPS URLs; do not trust public JSON fields before validation.
