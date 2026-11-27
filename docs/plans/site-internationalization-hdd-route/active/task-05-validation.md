# Task 05: Validation and Security Review

**Objective:** Verify the integrated localization and route behavior and close applicable trust-boundary review items.

**Dependencies:** Tasks 02, 03, and 04.

**Files:**
- Add or update focused tests for locale state, page copy, route resolution, and metadata.
- Review the complete implementation diff; edit production code only by returning findings to its owning task.

**Steps:**
- [ ] Re-run focused tests and production build after the Task 05 fixes. Earlier evidence: the Task 02 tests passed 8/8 and the Task 04 build passed. The focused security-audit skill requires OS-enforced network isolation, scratch-only writes, and explicit CPU/memory/process/file/disk/time limits; the available environment cannot enforce all of these, so target code was not run after the fixes.
- [x] Verify post-fix browser behavior: Thai category search for `โปรแกรม` returns the category and two links; on `/hdd`, the US/HDD filters and `Western Digital` query remain selected after switching to English. Restored the saved locale to Thai and reloaded `/hdd`.
- [x] Check responsive header at 375px, 390px, and 640px: document width matched the viewport at each size; keyboard Tab reached the theme control with a visible focus ring at 640px. Restored the browser's default viewport afterward.
- [x] Complete a focused, source-only security review for localStorage locale parsing, deal JSON validation, HTTPS links, and route handling. The independent Sol reviewer found no confirmed vulnerability; fixes were re-reviewed read-only.
- [ ] Update the overview and move this task file from `queue/` to `done/` only after all acceptance criteria pass.

**Remaining validation:** Tests and production build have not been rerun after the Task 05 source fixes. Earlier tests/build passed before those fixes; browser checks now pass on the updated app.

**Acceptance criteria:** Both locales and all routes pass focused verification, deal links accept only HTTPS destinations from validated data, and the focused security review has no unresolved confirmed findings.
