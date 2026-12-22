# Shared UI visual reference

This standalone fixture exercises the Leptos components together with the real
React components from `apps/web/src/components/ui`. Both use the existing GURU
token stylesheet. The fixture runs separately for local verification.

From the repository root, install the locked pnpm/Cargo dependencies. Start the
React fixture and the Rust fixture in separate terminals:

```sh
pnpm --filter @guru/web exec vite --host 127.0.0.1 --port 5189 --strictPort
cd crates/ui/visual
trunk serve --release --cargo-profile web-release
```

Run the paired Playwright capture after both servers are ready:

```sh
GURU_UI_VISUAL_OUTPUT=/tmp/guru-ui-visual \
  pnpm --filter @guru/web test:ui-visual
```

The default endpoints are `http://127.0.0.1:5189/e2e/ui-visual/` and
`http://127.0.0.1:5190/`. They can be overridden with the corresponding
`GURU_UI_REACT_ORIGIN` and `GURU_UI_RUST_ORIGIN` environment variables. The
script uses the same fixed clock, browser, Russian locale, timezone, themes,
viewport sizes and screenshot scale as the S0.3 visual baseline. Each state
retains the React screenshot, Rust screenshot, exact RGBA pixel-difference image
and a manifest with dimensions and hashes. It fails on any unexplained
difference.

The fixture checks the original field association/error precedence, native input
behavior, textarea wrapping, form submission, selection, checkbox, status pills,
remembered disclosure behavior, anchored popover dismissal and native modal
focus. Caller-specific component styles, loading/validation variants, and
feature integrations require additional paired coverage as those features are
migrated. See `PLAN.MD`, Section 6.

The reference native React dialog removed on Escape does not return focus to its
trigger in Chromium. The Leptos dialog restores that focus as explicitly
required by Section 6. The manifest records focus return for both variants.
Opened dialog pixels have the same strict comparison requirement.

Chromium's native modal backdrop can round the compositing color of a few
underlying rounded-edge pixels differently between identical React contexts. The
comparison accepts only an RGB delta of at most one at an exact coordinate
outside the dialog, with unchanged alpha, when an independent same-state React
repeat produces the exact alternate color. It retains the repeat images, raw
cross-diff, repeat diffs, coordinates and colors in the manifest. The comparator
rejects all unverified pixel differences.

If a completed run has only unresolved, isolated modal-compositing differences,
`GURU_UI_VISUAL_RESUME_NOISE=1` validates the existing screenshot hashes, keeps
those exact cross-pair pixels, and captures up to six additional independent
React contexts while preserving the original cross pair. Other component
failures require separate verification.

## Recorded verification

On 2026-12-22, the initial shared primitive fixture passed the native and WASM
Clippy checks, four Rust unit tests, TypeScript fixture validation, Knip, ESLint
and optimized Trunk build. Real Chromium 160.0.8195.19 used Playwright 1.66.0,
the existing S0.3 font and viewport environment, with no screenshot masks or
modified design tokens.

The 20 paired states (initial, edited/focus, open popover, pointer-open modal
and keyboard-open modal, each at light/dark × 1440/390) include 18 pixel-exact
pairs. The remaining keyboard-modal pairs had only the following independently
reproduced reference backdrop differences:

| State      | Raw differing pixels | Maximum RGB-channel delta | Exact coordinates (inclusive bounds) | Confirmed alternate reference pixels |
| ---------- | -------------------: | ------------------------: | ------------------------------------ | -----------------------------------: |
| Light 1440 |                   14 |                         1 | x 381–388, y 180–269                 |                                   14 |
| Dark 1440  |                    7 |                         1 | x 1051–1058, y 230–269               |                                    7 |

The manifest retains every coordinate/color pair and all reference repeats; all
21 alternate colors were reproduced at exactly the same outside-dialog
positions. All eight modal dismissals returned focus in Leptos, matching the
explicit Section 6 accessibility requirement. The React reference loses trigger
focus when unmounting on Escape. All other tested interactions match.

The raw evidence remains at
`/var/lib/rex/projects/guru-rust-baseline-evidence/F04.1/paired/`. Manifest
SHA-256: `39535139348fe22deaa49876cdfda716eb242e398e26e4b99312c6b9e4d38f46`. The
76 PNGs include all pairs, raw pixel diffs and independent reference repeat
evidence. Screenshot and repeat hashes were independently verified.

The original shared exports in `apps/web/src/components/ui/index.tsx` are
covered by `guru-ui`, with `useAutoGrow` expressed internally as the textarea
layout effect and width observer. Native `title` attributes are the existing
React tooltip mechanism; native `confirm` is used in row/list actions. The React
application has feature-specific selection buttons with `aria-pressed`, not a
shared tab primitive. `ChoiceGroup` and `ChoiceButton` implement the
product-picker and segmentation style; other feature-specific variants, inline
dialogs, the new-version overlay and full row actions must be paired-tested in
their owning feature slices before F04.1 is marked complete.

The auxiliary fixture covers native title attributes on named buttons, keyboard
focus, cancellation/acceptance of the actual browser confirmation prompt, and
empty-table colspan/header semantics. Run it in the same servers with
`GURU_UI_VISUAL_EXTRAS=1` and a separate `GURU_UI_VISUAL_OUTPUT` directory. The
confirmation test uses the same native browser prompt on both frontends. The
image capture occurs after the decision with keyboard focus on the tooltip
button and the pointer at the page corner.

Eight additional paired states passed. Seven were pixel-exact. The dark 1440
confirmed-state pair differed at nine RGB pixels (maximum per-channel delta one)
on the secondary button's rounded right border, x 626–627 and y 66–95.
`GURU_UI_VISUAL_REPEAT_EXTRAS=1` independently reproduced all nine alternate
colors in React at the exact coordinates and verified equal DOM bounding
rectangles, text, computed styles and keyboard focus. The manifest retains all
six repeat captures, cross and repeat pixel diffs, coordinates and colors. The
selector for this allowance is specific to the auxiliary confirmed state and its
measured rounded border. Unverified pixels fail the comparator.

Auxiliary evidence is at
`/var/lib/rex/projects/guru-rust-baseline-evidence/F04.1/extras/`. The manifest
SHA-256 is `0a7c8954215369b780d8f395a413e5d0b21fbc0256220c095e496ddecbb4f007`.
The 36 PNGs retain the paired and repeat evidence. The earlier capture with
simultaneous pointer hover is preserved separately in
`extras-simultaneous-hover/`.

Reactive caller compatibility is verified with `GURU_UI_VISUAL_REACTIVE=1` using
a separate output directory. Button variants and disclosure default-open state
accept Leptos signals while retaining their static defaults. The fixture changes
the button variant and opens the detail programmatically, verifies that
programmatic opening leaves the saved preference unset, and then confirms that a
manual close remains authoritative across later reactive default changes. All
eight initial/active pairs are pixel-exact across both themes and viewport
sizes. The original static fixture was captured again after this change and all
eight initial React/Rust screenshot hashes match their earlier evidence.

The reactive manifest at `F04.1/reactive/manifest.json` has SHA-256
`e0bbef59e7d1cc75b2ff7a7b046fc85fde82d1b53db38682c50c31f7f94f2b82`. The static
recheck manifest at `F04.1/static-recheck/manifest.json` has SHA-256
`1051ae545a99f25017434fcc7fbb4bbe09da59c2bde1a5ab1413997ab9fd2348`. Both are
under the shared evidence directory above. Total verified paired states are 36,
including 33 pixel-exact pairs and 30 independently reproduced reference pixels.
