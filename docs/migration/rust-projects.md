# Authenticated projects list (F05.1)

The Rust project list uses the shared `ApiQueries.projects` observations keyed
by the current authenticated session and the archive filter. The list is keyed
by the server project ID; each row reads its current data from the same query.
Create and update send the existing typed API requests, invalidate the project
list for the active session and update the shared project detail on a confirmed
save. The global sidebar invalidation stays with the query cache.

Rename and lifecycle changes send the displayed project's optimistic version in
`If-Match`. On a real 409 the editor retains the draft and refreshes the
confirmed project list. On success it closes the editor. Requests completing
after the auth generation changes cannot update the new user's query cache. The
server enforces the existing organization and role restrictions, which are also
exercised by the browser verification.

The no-props `AppHeader` uses the confirmed `Me`, preserves the existing
responsive markup and theme preference under `guru:theme`, and sends the
existing logout request. Only its confirmed completion clears the active session
cache. The protected route guard then requires authentication again. The project
shell workstream can reuse this component independently.

## Reproduction

Use the same isolated real API and production React/Rust previews as
[authentication](rust-authentication.md). Create a separate synthetic account
with one active project and one archived project, plus the reference empty user.
The fixture file is local and contains disposable credentials; do not commit it.

```sh
export GURU_REFERENCE_FIXTURE=/path/to/visual-fixture.json
export GURU_PROJECT_FIXTURE=/path/to/project-fixture.json
export GURU_REFERENCE_ORIGIN=http://127.0.0.1:5189
export GURU_RUST_ORIGIN=http://127.0.0.1:5193
export GURU_F05_PROJECT_OUTPUT=/path/to/project-evidence
pnpm --filter @guru/web test:rust-project-fixture
pnpm --filter @guru/web test:rust-project-pair
```

The browser suite uses the same fixed time, fonts, locale, viewport and theme
settings as the reference. It checks the projects list, archived filter, empty
user, entered create value, focused rename input including the caret and
horizontal scroll position on narrow viewports, real create and rename
validation, a held real create response, and the server's 409 conflict state.
The candidate must load an actual same-origin WASM asset. Every raw pair retains
its hashes, exact RGBA comparison and layout/font/route/theme evidence. The test
exits unsuccessfully on any raw differing pair or failed scenario.

The mutation journey uses a separate synthetic registration per run. It verifies
create, cancel, rename with the exact If-Match header, an external API update
and resulting 409, archive/restore with updated versions, forbidden cross-
organization reads and writes, theme selection/local storage and logout with an
actual 204/401 session transition. The action never writes to the production
API.

For the administrator role case, register a separate disposable user, promote
it with `guru-api set-role --email <fixture-email> --role admin` against the
explicit isolated database, and supply its local fixture JSON via
`GURU_PROJECT_ADMIN_FIXTURE`. Include its `email`, `password`, and the
`activeId`/`activeName` of a project belonging to a different organization.
The same behavior runner then verifies that both real frontends list, read and
version-edit that foreign project successfully as the administrator.

For independent recaptures use separate evidence directories and
`GURU_F05_COMBINATION=dark-390`, `GURU_F05_SCENARIO=projects-rename`,
`GURU_F05_VISUAL_ONLY=1` or `GURU_F05_BEHAVIOR_ONLY=1`. All screenshots retain
the entire page, including any horizontal overflow present in the React
reference; no masking or blanket tolerance is used.
