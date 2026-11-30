# Task 03: Integrated Build and Visual Review

**Status:** queue

**Objective:** Confirm the integrated visual changes build and work across target routes, locales, themes, and viewport widths; deliver real screenshot evidence.

**Read first:** `../../README.md`, `../../spec.md`, Task 01 and Task 02 diffs/evidence, then this task.

**Dependencies:** Tasks 01 and 02 are complete and their focused validation is recorded.

**Files in scope:** No planned source edits. Review `/`, `/port`, and `/hdd`, the current Vite invocation/configuration, and the integrated diff. If a defect requires source changes, report the exact route/viewport/file and add the fix to the owning task before editing.

**Steps:**
- [ ] Run `npm run build`; record the command and exit result. Do not add or run automated tests unless requested.
- [ ] Open `/`, `/port`, and `/hdd` in Thai and English at 375px and 1280px using the existing preview on port 5174; capture actual rendered screenshots for each route/locale pair. Verify the current user-requested IP only if the existing server is already reachable there; do not widen its binding to make this check pass.
- [ ] At 320px, 414px, and 768px, check horizontal overflow, clipped primary content, long Thai labels, wrapped actions, and card-to-heading alignment.
- [ ] Check light and dark themes for readable text, visible keyboard focus, and primary-action contrast.
- [ ] Confirm one `h1` on `/hdd`, and exercise search/filter, sorting, region switch, copy/open, and affiliate CTA paths without changing their data or destinations.
- [ ] Record screenshot locations, the exact route/locale/viewport/theme coverage, build result, any issue, and any unchecked state in this task file. Never claim a state was verified without direct evidence.
- [ ] Read `agents/references/routing.md` as required by `AGENTS.md`, select one read-only reviewer, and ask them to inspect the diff against `spec.md`. Send the reviewer owned paths, acceptance criteria, build result, and real screenshots. Resolve any valid finding before marking the plan done.
- [ ] Run a focused, read-only `security-audit` review of the Vite invocation/configuration and diff. Confirm the preview binding was not broadened and that app data/link/action boundaries remain unchanged.

**Acceptance criteria:** Build succeeds; no horizontal overflow or clipped primary content at checked widths; both locales and themes are readable; the core interactions above still work; real screenshots and precise coverage notes are recorded.

**Security:** The existing IP-accessible preview is a network surface. Review the current invocation/config only; do not change host binding, firewall rules, or network exposure. Consider requests from other LAN devices and unintended development-resource exposure; keep the listener at the already-authorized scope and do not expose secrets. Preserve all app destinations and data flows. Stop if wider exposure appears necessary.
