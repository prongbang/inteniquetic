# Web Layout and Item Card Refresh

**Status:** Awaiting user review. Do not edit application source until the user approves `spec.md` and selects an execution method.

**Goal:** Improve visual hierarchy on Home, Developer Hub, and HDD pages. Make product, project, and deal cards feel related while keeping the information and actions specific to each item type.

**Architecture:** Keep the existing Vue pages and component boundaries. Use one restrained editorial visual language with distinct card layouts for each content type. Do not add dependencies or a generic card abstraction.

**Tech stack:** Vue 3, TypeScript, Vite, Tailwind CSS.

**Spec:** [`spec.md`](spec.md). This is a proposed design based on the user's request; the editorial direction is not yet approved.

## Start Here

1. Read this overview, `spec.md`, then the assigned task file.
2. Before implementation or review, call Bootes `resolve_context` with the task, project, owned paths, and agent role. Read the relevant project instructions and skills returned by Bootes.
3. Inspect `git status --short` and the current source before editing. The baseline when this plan was written already had edits in `src/components/launchpad/ProductSection.vue`, `src/components/ui/Shell.vue`, `src/pages/HomePage.vue`, and `src/style.css`, plus untracked `.claude/`. Preserve these changes; do not reset, stash, overwrite unrelated work, or assume the baseline is unchanged.
4. Follow tasks in order. Keep the overview and task statuses synchronized. Do not commit, publish, deploy, or alter data/action behavior as part of this plan.

## Scope

- In scope: visual hierarchy and responsive layout on `/`, `/port`, and `/hdd`; product, project, and HDD offer cards; headings, spacing, filters, and card actions' placement.
- Out of scope: privacy-policy content, route behavior, data schemas, deal ranking/filter logic, copy/localization content, analytics, affiliate destinations/tracking, clipboard/open behavior, dependencies, and global redesign beyond the listed UI surfaces.

## Global Constraints

- Preserve Thai and English copy and all existing content. Reorder or restyle existing information only.
- Preserve routes, filters, sorting, region detection, data validation, loading/error/empty states, affiliate tracking, clipboard actions, and outbound links.
- Preserve existing edits listed in Start Here. Do not modify `src/style.css` unless the user approves an explicit scope change.
- Do not add or run automated tests unless requested. Run the existing build once in Task 03 and manually inspect rendered UI as specified there.
- Use real browser screenshots as evidence; never use placeholder image links. Record routes, locales, viewports, and any unchecked states.

## Security

- **Application data and actions:** Visual-only edits must preserve deal validation, Vue text interpolation, routes, external link destinations/attributes, affiliate tracking, and clipboard behavior. These application boundaries are not changed by the planned work.
- **Preview network surface:** The user previously requested access by IP on port 5174. Use the already-running preview on that port if its current binding is available; do not widen its host binding, change firewall rules, or expose another interface. A LAN-accessible Vite server can receive requests from other devices on that network and serve development resources. Do not expose secrets or unrelated files; if the existing listener is unavailable or its binding needs to change, stop and report that blocker rather than widening exposure.
- Task 03 includes a focused, read-only `security-audit` review of the existing Vite configuration/invocation and the implementation diff before completion. If data handling, link behavior, or network exposure changes, update this assessment first.

## Task Status

| ID | Task | Status | Depends on |
|---|---|---|---|
| 01 | [Home and Developer Hub layout/cards](queue/task-01-home-port-layout.md) | queue | — |
| 02 | [HDD layout/deal cards](queue/task-02-hdd-layout-cards.md) | queue | 01 |
| 03 | [Integrated build and visual review](queue/task-03-responsive-visual-review.md) | queue | 01, 02 |
