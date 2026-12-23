# X01a — Navigator routes

The rest of the navigator panel after the selection form (F05.2b3): the goal
route, the quick routes «Компания целиком» and «Продукт или услуга целиком», the
product sidebar lists and the deep links.

| React (`features/navigator`)            | Rust                                     |
| --------------------------------------- | ---------------------------------------- |
| `navigator-route.tsx`                   | `GoalRoute` (`navigator/routes.rs`)      |
| `navigator-quick.tsx`                   | `QuickRoute` (`navigator/routes.rs`)     |
| `navigator-missing.tsx`                 | `MissingDetails` (`navigator/routes.rs`) |
| `navTarget` (`navigator-anchors.ts`)    | `nav_target` (`navigator/targets.rs`)    |
| `navigator-*-model.ts`, `unit-title.ts` | `navigator/targets.rs`                   |
| `product-sidebar.ts`, `GateLink`        | `ProductSidebar`, `routes/shell.rs`      |
| `use-open-target.ts`, `revealTarget`    | `navigator/open_target.rs` (G01C.2b)     |

`targets.rs` has no browser code, so the cases of `navigator.test.ts` and
`navigator-missing.test.ts` run as native tests.

## Behaviour to know when porting a gate

- `nav_target(gate, key, level, product)` is the only list of step addresses. A
  gate page must give its blocks the ids and `data-*` attributes used there;
  then steps, «Не хватает:» lines and sidebar lists open them without changes.
- A gate that keeps the target in a lazily mounted group needs `parent`: it is
  opened first, and is revealed itself if the target does not appear.
- Opening a product step first saves the shared product selection, then changes
  the route, then opens, focuses and scrolls to the block.
- A click in a company list only opens the block and leaves the focus on the
  link; a navigator step also moves the focus into the block.
- Until the product's steps have loaded, the sidebar shows the company lists.
- Another view, product or goal mounts the panel area again, so the focus and
  the chosen source gate are reset, as in React.

`LeadEconomicLimits` had a second copy in `analytics/unit_economics.rs`; both
users now share `features/lead_economic_limits.rs`.

## Not verified yet

Targets on pages that are not ported: the other Gate 1 blocks, Gates 2–6 and the
passport (X01b). The journey opens one product step in each of Gates 2–5 and
compares the route, the stored state and the sidebar; whether the block opens
and takes the focus has to be checked with each page. Gate 6 and passport
addresses are covered by native tests only.

## Reproduction

The stack is the one of [project-shell.md](project-shell.md).

```sh
GURU_NAVIGATOR_OUTPUT=/path/to/evidence \
  pnpm --filter @guru/web test:rust-navigator-pair
```

`GURU_NAVIGATOR_SCENARIO` runs one scenario, or the journey alone with
`behavior`. The panel scrolls inside itself, so the pairs use viewports high
enough to show all of it, and the script fails if anything stays hidden.

@@RESULTS@@
