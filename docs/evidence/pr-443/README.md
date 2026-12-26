# PR #443 browser evidence

The captures use disposable loopback projects and synthetic data. The exact
candidate was `096edf67af2c-51953236719-1` from the
[Rust web CI run](https://github.com/asyncfinkd/guru/actions/runs/51953236719).
The before captures use `64a77067e2f8-51952023891-1`, except for #310, which
uses `8a4858aa9252-51943154179-1`.

- #296 shows the existing error alert on a failed primary action and a failed
  archive action. Four injected HTTP failures left the goals and product
  selection intact. Successful retries and reload preserved the real state.
- #302 shows Gate 1 for both a product and a service at 390 px and 1440 px.
  Each comparison retained its controls, disclosures and accessible group names.
- #304 compares the exact Webmaster destination at 390 px and 1440 px.
  The selected product remained intact and the earlier tool was restored on
  plain Gate 4 navigation. An unavailable company tool displayed its reason.
- #305 compares the forecast plan picker at 390 px and 1440 px. The option and
  summary share the same readable page label. The saved version ID remains the
  picker value, and the narrow picker fits its card.
- #310 compares current product goal text at 390 px and 1440 px. The text appears
  once, the source link opens the product goal, and historical snapshots keep
  their dates, conditions, budgets and source links.

The private API was used for browser fixtures. The API change in #300 was
checked separately by the native workspace integration suite.
