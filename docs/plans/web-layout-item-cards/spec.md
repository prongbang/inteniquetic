# Design Spec: Web Layout and Item Cards

## Intent

Make every route easier to scan and make product, project, and deal items feel like parts of one site. The site already has a warm neutral background and orange accent. Continue that direction with less decoration and stronger content hierarchy. Present the privacy policy as a readable document rather than a stack of unrelated cards.

## Goals

- Group each section heading, supporting sentence, count/controls, and item collection so the relationship is obvious.
- Give product, project, and drive cards a consistent surface, spacing, typography rhythm, and action placement.
- Keep each card type's most useful information prominent instead of making every card identical.
- Make the layouts readable in Thai and English on narrow and wide screens.

## Non-goals

- Do not redesign the brand, replace the current palette, add animation, install dependencies, or introduce a shared generic card component.
- Do not change product/deal content, URLs, ranking, search, filters, sorting, region detection, tracking, copy/open behavior, or routes.
- Do not change privacy-policy wording or claims in this workstream.

## Approaches

| Approach | Shape | Trade-off |
|---|---|---|
| A. Editorial cards (approved) | Warm neutral surfaces, a restrained orange accent, clear section typography, and moderately spacious cards with one obvious action. | Easier to read and feels less templated; fewer items fit above the fold. |
| B. Compact catalog | Smaller cards, shorter summaries, tighter rows, and more visible items per viewport. | Better for scanning many links; less room for clear item differences and Thai descriptions. |

The user approved A earlier and expanded the scope to all website routes. If they revise A, update this spec and its task files before implementation.

## Visual Rules

- Use the existing warm-neutral page background and orange for primary emphasis. Avoid blue/cyan hero gradients, glow, strong shadows, multiple competing accent colors, and decorative badge piles.
- Use a consistent 4px/8px spacing rhythm. Keep card corners near 16px and card padding around 16–20px. Prefer a thin neutral border and subtle surface contrast over heavy shadow.
- Avoid a card nested inside another card. A section group should use a heading, divider/spacing, and its item grid; cards belong to the items themselves.
- Align section title and description with their item grid. Counts and controls are secondary and must not compete with the title or primary action.
- Preserve visible keyboard focus, readable contrast in both themes, and touch targets of at least 44px for primary interactive controls.
- Keep the shared navigation usable on narrow screens, show the current route clearly, and keep every existing destination available.

## Page Structure

### Home `/`

Keep the current content order: hero, benefits, HDD top deals, then products. Reduce oversized vertical gaps and make each section heading visually lead into the corresponding content. Do not add a new section or duplicate the same message in a heading and subtitle.

### Developer Hub `/port`

Keep the current order: page introduction and filters, built products, highlights, then project categories. Use a restrained page introduction. Place search first and category filters directly below it as one compact control group. Category headings and descriptions should lead directly into project cards without a second outer card surface.

### HDD deals `/hdd`

Keep exactly one page-level `h1`. Retain a concise introduction, region context, search/filter controls, result count, offer list, and spotlight deals. The inner `StorageDealsSection` must not repeat the page title as a competing hero; keep update/FX metadata beside the region context and keep secondary spotlight picks after the current results.

### Privacy `/privacy`

Keep the existing page title, update date, section order, policy statements, and contact details. Present the policy as one readable document with clear section headings and dividers; keep the contact block visually distinct. Use comfortable long-form type size and line-height for both locales.

## Card Content Hierarchy

- **Product card:** icon + product name/category; short summary; existing highlights as a compact text row rather than a stack of decorative pills; primary “Open product” action and secondary copy action at the bottom.
- **Project card:** host/kind as quiet metadata; full project title as the strongest text; host/URL as secondary detail; aligned open/copy actions. Keep long URLs secondary and safely truncated without truncating the project title.
- **HDD deal card:** brand/model and capacity first; store/region as secondary metadata; local price as primary numeric value; USD per TB as comparison value; CMR or discount as one compact factual badge when present; one clear deal action.

Cards may differ in content arrangement when the data requires it. Consistency comes from surfaces, spacing, type scale, and action placement, not identical contents.

## Acceptance Criteria

1. Home, Developer Hub, and HDD each have a visible hierarchy from page introduction to section headings to item grids; Privacy has a clear document hierarchy and comfortable long-form reading measure.
2. `/hdd` has one page-level `h1`; no repeated large hero delays the filters and offer list.
3. Product, project, and HDD cards share the specified visual fundamentals while prioritizing their different content.
4. No primary product/project title, drive model, capacity, or primary price is clipped or truncated at the checked widths.
5. Thai and English layouts preserve their current copy; privacy statements and claims are unchanged; filters, counts, labels, and actions remain usable.
6. All route, data, and action behavior remains unchanged.

## Security Assessment

No application trust boundary is intended to change. Existing deal JSON validation, text escaping, local data loading, external link targets and attributes, affiliate tracking, clipboard behavior, and routes must remain intact. Preview validation must not alter Vite host binding or expose the dev server on additional interfaces.
