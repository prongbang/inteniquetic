# Task 04: Integrated Build and Visual Review

**Status:** in progress

**Objective:** Confirm the integrated visual changes build and work across target routes, locales, themes, and viewport widths; deliver real screenshot evidence.

**Read first:** `../../README.md`, `../../spec.md`, Task 01 and Task 02 diffs/evidence, then this task.

**Dependencies:** Tasks 01, 02, and 03 are complete and their focused validation is recorded.

**Files in scope:** No planned source edits. Review `/`, `/port`, `/hdd`, and `/privacy`, the current Vite invocation/configuration, and the integrated diff. If a defect requires source changes, report the exact route/viewport/file and add the fix to the owning task before editing.

**Steps:**
- [x] Run `npm run build`; record the command and exit result. Do not add or run automated tests unless requested.
- [ ] Open `/`, `/port`, `/hdd`, and `/privacy` in Thai and English at 375px and 1280px using the existing preview on port 5174; capture actual rendered screenshots for each route/locale pair. Verify the current user-requested IP only if the existing server is already reachable there; do not widen its binding to make this check pass. Partial: all routes visually inspected at desktop in Thai and English; English desktop was checked in light and dark themes. Mobile screenshot coverage is English on Port/HDD/Privacy and Thai on HDD; other mobile combinations remain unchecked.
- [x] At 320px, 414px, and 768px, check horizontal overflow, clipped primary content, long Thai labels, wrapped actions, and card-to-heading alignment. Recorded browser measurements showed no horizontal overflow and exactly one `h1` across all routes at those widths; screenshots for every detail are not archived.
- [ ] Check light and dark themes for readable text, visible keyboard focus, and primary-action contrast. Partial: all routes were inspected in dark and English light themes at desktop; keyboard focus was visibly checked on the Privacy route; light-theme screenshots for Thai and mobile, plus primary-action contrast across routes, remain unchecked.
- [ ] Confirm one `h1` on `/hdd`, unchanged privacy wording, and exercise search/filter, sorting, region switch, copy/open, and affiliate CTA paths without changing their data or destinations. Partial: h1, copy diff, filter/search, sorting, region, CMR, and empty states were checked; copy/open and affiliate CTA actions were not triggered.
- [ ] Record screenshot locations, the exact route/locale/viewport/theme coverage, build result, any issue, and any unchecked state in this task file. Never claim a state was verified without direct evidence.
- [x] Read `agents/references/routing.md` as required by `AGENTS.md`, select one read-only reviewer, and ask them to inspect the diff against `spec.md`. The reviewer found no actionable source issue; screenshot matrix gaps remain tracked below.
- [x] Run a focused, read-only `security-audit` review of the Vite invocation/configuration and diff. Confirm the preview binding was not broadened and that app data/link/action boundaries remain unchanged.

**Validation evidence:** `npm run build` passed (`vue-tsc -b && vite build`; 1,816 modules transformed). `git diff --check` passed. Reviewer Luna reported no actionable findings; the route/locale/theme screenshot matrix was called out as incomplete. The preview stopped once during review, was restarted on the already requested `0.0.0.0:5174`, and returned HTTP 200; the live HDD page then loaded five local offers. CUA screenshots were inspected live, not saved as files. All four routes were inspected in English at desktop in light and dark themes; keyboard Tab showed a visible focus ring on the Privacy route's language control.

**Focused security review:** Source-only review of `vite.config.ts`, the authorized Vite CLI invocation, and changed UI diff. `vite.config.ts` adds no host/port setting; the running preview uses the already authorized `0.0.0.0:5174` binding. Deal JSON validation (`isValidStorageDealsReport`), Vue text interpolation, external destinations, affiliate tracking, and clipboard/open handlers were not changed. No `v-html`, new network call, dependency, or data/action boundary was introduced. No source security finding identified. This is a focused diff review, not a full repository audit or an independent probe of LAN exposure.

**Remaining before completion:** Finish the screenshot matrix and light-theme checks across routes, check keyboard focus, and exercise copy/open and affiliate paths without changing destinations. Current coverage is intentionally partial; no task should be marked done yet.

**Acceptance criteria:** Build succeeds; no horizontal overflow or clipped primary content at checked widths; both locales and themes are readable; the core interactions above still work; real screenshots and precise coverage notes are recorded.

**Security:** The existing IP-accessible preview is a network surface. Review the current invocation/config only; do not change host binding, firewall rules, or network exposure. Consider requests from other LAN devices and unintended development-resource exposure; keep the listener at the already-authorized scope and do not expose secrets. Preserve all app destinations and data flows. Stop if wider exposure appears necessary.
