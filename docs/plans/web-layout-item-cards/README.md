# Web Layout and Item Card Refresh

**Status:** In progress. The user approved the editorial direction and subagent-driven execution earlier, then expanded scope to every website route, including HDD and Privacy.

**Goal:** Redesign all four routes (`/`, `/port`, `/hdd`, `/privacy`) as one coherent site. Make product, project, and deal items feel related while keeping each page's content and actions clear.

**Architecture:** Keep the existing Vue pages and component boundaries. Use one restrained editorial visual language with distinct card layouts for each content type. Do not add dependencies or a generic card abstraction.

**Tech stack:** Vue 3, TypeScript, Vite, Tailwind CSS.

**Spec:** [`spec.md`](spec.md). The user approved the editorial direction; the user's latest request adds the Privacy route.

## Start Here

1. Read this overview, `spec.md`, then the assigned task file.
2. Before implementation or review, call Bootes `resolve_context` with the task, project, owned paths, and agent role. Read the relevant project instructions and skills returned by Bootes.
3. Inspect `git status --short` and the current source before editing. The baseline when this plan was written already had edits in `src/components/launchpad/ProductSection.vue`, `src/components/ui/Shell.vue`, `src/pages/HomePage.vue`, and `src/style.css`, plus untracked `.claude/`. Preserve these changes; do not reset, stash, overwrite unrelated work, or assume the baseline is unchanged.
4. Follow tasks in order. Keep the overview and task statuses synchronized. Do not commit, publish, deploy, or alter data/action behavior as part of this plan.

## Scope

- In scope: visual hierarchy and responsive layout on `/`, `/port`, `/hdd`, and `/privacy`; product, project, and HDD offer cards; legal document readability; headings, spacing, filters, and action placement.
- Out of scope: privacy-policy wording/claims, route behavior, data schemas, deal ranking/filter logic, copy/localization content, analytics, affiliate destinations/tracking, clipboard/open behavior, dependencies, and redesign beyond the listed UI surfaces.

## Global Constraints

- Preserve Thai and English copy and all existing content, including every privacy-policy statement. Reorder or restyle existing information only.
- Preserve routes, filters, sorting, region detection, data validation, loading/error/empty states, affiliate tracking, clipboard actions, and outbound links.
- Preserve existing edits listed in Start Here. Do not modify `src/style.css` unless the user approves an explicit scope change.
- Do not add or run automated tests unless requested. Run the existing build once in Task 04 and manually inspect rendered UI as specified there.
- Use real browser screenshots as evidence; never use placeholder image links. Record routes, locales, viewports, and any unchecked states.

## Security

- **Application data and actions:** HDD JSON, external deal destinations, and clipboard actions are existing boundaries. Relevant attack classes include HTML/attribute injection and deceptive link destinations. Preserve `isValidStorageDealsReport`, Vue text interpolation, exact destinations and `rel` attributes, affiliate tracking, and clipboard behavior; this work is visual-only.
- **Preview network surface:** The user requested IP access on port 5174 and the existing Vite server is already reachable there. Other LAN devices can request development resources. Keep the current process, port, and binding unchanged; do not alter firewall rules, add listeners, or expose another interface.
- No new authentication, input parsing, data isolation, secrets/config, dependency, or process-spawning boundary is introduced.
- Task 04 includes a focused, read-only `security-audit` review of the existing Vite configuration/invocation and the implementation diff before completion. If data handling, link behavior, or network exposure changes, update this assessment first.

## Task Status

| ID | Task | Status | Depends on |
|---|---|---|---|
| 01 | [Home and Developer Hub layout/cards](queue/task-01-home-port-layout.md) | in progress | — |
| 02 | [HDD layout/deal cards](queue/task-02-hdd-layout-cards.md) | in progress | 01 |
| 03 | [Privacy page layout](queue/task-03-privacy-page-layout.md) | in progress | 01 |
| 04 | [Integrated build and visual review](queue/task-04-responsive-visual-review.md) | in progress | 01, 02, 03 |
