# Shared UI visual reference

This standalone fixture exercises the Leptos components together with the real
React components from `apps/web/src/components/ui`. Both use the existing GURU
token stylesheet. It is not a product route or deployed application.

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
required by Section 6. The manifest records focus return for both variants;
opened dialog pixels still have the same strict comparison requirement.

Chromium's native modal backdrop can round the compositing color of a few
underlying rounded-edge pixels differently between identical React contexts. The
comparison accepts only an RGB delta of at most one at an exact coordinate
outside the dialog, with unchanged alpha, when an independent same-state React
repeat produces the exact alternate color. It retains the repeat images, raw
cross-diff, repeat diffs, coordinates and colors in the manifest. All other
pixel differences fail; there is no region mask or general tolerance.

If a completed run has only unresolved, isolated modal-compositing differences,
`GURU_UI_VISUAL_RESUME_NOISE=1` validates the existing screenshot hashes, keeps
those exact cross-pair pixels, and captures up to six additional independent
React contexts. It does not replace the original cross pair or retry other
failed component states.
