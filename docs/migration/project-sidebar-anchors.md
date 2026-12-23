# F05.2a — Project sidebar anchors

The existing reference is `apps/web/src/features/gates/sidebar-anchors.ts`. The
Rust implementation in `apps/web-rs/src/routes/sidebar_anchors.rs` keeps all
company step-to-anchor mappings, including nested site audit, Metrika counter
and conversion goal, grouped traffic channels, marketing tools and journal
tasks. It retains the existing fallback rules for unknown steps and translation
key/title selection.

The browser `reveal` helper opens the optional lazy parent, then all enclosing
details and the target details, polls with requestAnimationFrame up to the
caller-provided timeout, and applies the same delayed smooth start-aligned
scroll. The programmatic disclosure change leaves the existing manual preference
rules to the shared UI component.

## Verification

Native Rust anchor/title tests and native/WASM Clippy passed. The Chromium WASM
probe compared 30-plus actual reference mapping/title cases and ran the real
React `reveal` source and the Rust equivalent against the same nested, lazily
mounted DOM. Both opened the parent, nested details and target, and produced one
smooth start-aligned scroll. A missing target timed out without another scroll.

Reproduce by compiling `sidebar_anchors_probe` for `wasm32-unknown-unknown`,
using `wasm-bindgen --target web --out-name probe` in a temporary directory,
serving that directory with an `index.html`, then running
`GURU_SIDEBAR_PROBE_ORIGIN=http://127.0.0.1:58210 pnpm --filter @guru/web test:rust-sidebar-anchors`.

The actual shell, shared product selection, navigator integration, exports,
quick task and complete paired visual checks remain in F05.2.
