# Changelog

All notable changes to gh-board are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.19.0] - 2026-12-16

### Changed

- Migrated timestamps from Chrono to Jiff, including the public Rust domain
  types. Custom date formats now use Jiff's `strftime` directives.
- Removed the Chrono unmaintained-advisory exception; Chrono is no longer in
  the dependency tree.
- Updated dependencies, including octocrab 0.55 and iocraft 0.9.7, and
  refreshed pinned CI action versions.

## [0.18.5] - 2026-12-09

### Changed

- Ignored `RUSTSEC-2026-0543` in `deny.toml` — `chrono` is unmaintained at all
  versions; accepted for now since it is both a direct dependency and pulled in
  by `octocrab`. The ignore is scoped to that advisory ID, so any future
  `chrono` vulnerability advisory still fails the checks.

### Security

- Bump `serde_json` 1.0.154 → 1.0.157, fixing RUSTSEC-2026-0649 (deserializing
  `RawValue` from a map skips JSON validation), RUSTSEC-2026-0650 (parsing
  deeply nested JSON into `Value` can overflow the stack despite the 128-depth
  limit), and RUSTSEC-2026-0659 (deserializing a `bool` map key from an input
  with a non-ASCII key produces a non-UTF-8 error message)

## [0.18.4] - 2026-10-30

### Security

- Bump `pulldown-cmark` 0.13.4 → 0.13.6, fixing RUSTSEC-2026-0414 (a wikilink
  with a pipe separator and empty display text, such as `[[a|]]`, leaks its
  child node's sibling chain, yielding exponentially many parser events)

## [0.18.3] - 2026-10-23

### Security

- Bump `tokio` 1.53.2 → 1.53.3, fixing RUSTSEC-2026-0386 (`AsyncFd::new` and
  related constructors accept any `T: AsRawFd` without ownership or validity,
  violating I/O safety)

## [0.18.2] - 2026-10-21

### Security

- Bump `rustls-webpki` 0.103.15 → 0.103.16, fixing RUSTSEC-2026-0382
  (certificate verification may accept certificate paths containing distrusted
  emSign intermediates, whose private keys are now well known)

### Changed

- Dropped stale `advisories.ignore` entries from `deny.toml` —
  `RUSTSEC-2023-0071` (rsa) and the commented `RUSTSEC-2020-0071` (time 0.1
  via chrono) no longer match any crate in the dependency tree
- **CI** — pinned workflow action digests refreshed (taiki-e/install-action
  v2.87.28, Renovate patch sweep #134)

## [0.18.1] - 2026-10-15

### Security

- Bump `rustls` 0.23.45 → 0.23.46, fixing RUSTSEC-2026-0346 (TLS secrets
  exposed via `Debug` impls of client session values), RUSTSEC-2026-0347
  (buffered application data sent to the outer server after ECH rejection)
  and RUSTSEC-2026-0348 (Brotli certificate decompression can allocate up
  to 1 GiB before authentication)

### Changed

- **Dependency updates** — Renovate patch sweep across `Cargo.lock` (no
  minor/major bumps, no functional changes, MSRV unchanged 1.95.0)
- **CI** — pinned workflow action digests refreshed (upload/download-artifact
  v7/v8 patch bumps, taiki-e/install-action, renovatebot/github-action)

## [0.18.0] - 2026-10-04

### Added

- **Dockerfile syntax highlighting** — markdown code blocks tagged
  `dockerfile`, `docker`, or `containerfile` are now highlighted via the
  maintained `tree-sitter-containerfile` grammar (WharfLab), which ships
  modern tree-sitter bindings and a highlights query

### Changed

- **Homebrew tap trust** — the release workflow now runs `brew trust --tap`
  before tapping the formula repo, instead of `brew trust` after Homebrew
  has already evaluated it (follow-up to the 0.17.1 `brew trust` addition)
- **CI playbook v1.9** — `dtolnay/rust-toolchain` replaced with
  `actions-rust-lang/setup-rust-toolchain` v2.0.0 (SHA-pinned, `cache: false`,
  `target:` instead of `targets:`); the now-unneeded `.github/zizmor.yml`
  superfluous-actions suppression was removed along with its paths-filter
  entry, and the poutine skip purl was updated to the new action
- **Local cargo warnings denied** — `.cargo/config.toml` now sets
  `[build] warnings = "deny"` so local builds deny cargo warnings (e.g.
  `cargo::unused_dependencies`) the same way CI does via
  `actions-rust-lang/setup-rust-toolchain`

### Fixed

- **Beta/nightly compatibility builds** — the unused `tree-sitter-dockerfile`
  dependency, declared since the initial commit but never wired into the
  markdown syntax highlighter, is removed; now that cargo warnings are
  denied it failed the beta and nightly clippy runs. The crate cannot be
  wired in cleanly anyway: it only ships tree-sitter 0.20 bindings and does
  not export a highlights query

## [0.17.4] - 2026-09-15

### Changed

- **Dependency updates** — `tree-sitter` and `tree-sitter-highlight` 0.26 →
    0.27: `Highlighter::highlight` gained a `cancellation_flag` argument (passed
    `None`); `rustls` bumped to 0.23.45. No functional changes, MSRV unchanged
    (1.95.0)
- **CI playbook v1.8** — workflow action digests updated to the v1.8 pins

## [0.17.3] - 2026-09-05

### Added

- **Manpage** — `man/gh-board.1` roff manpage covering options, commands,
  configuration, authentication, environment variables, and interactive
  controls; `make man` lints it with `mandoc` and it is wired into
  `make check-all`

## [0.17.2] - 2026-09-04

### Changed

- **Dependency updates** — `iocraft` 0.8 → 0.9.1: element colors now use
  iocraft's own `Color` type, so `Color::to_crossterm_color` was renamed to
  `Color::to_iocraft_color` (same mapping, same SGR output); the direct
  `crossterm` dependency was removed. No functional changes, MSRV unchanged
  (1.95.0)

## [0.17.1] - 2026-08-19

### Changed

- **Local verification workflow** — the `Makefile` now defines pre-push and
  pre-PR checks, dependency and workflow audits, Markdown linting, and coverage;
  the unused pre-commit configuration was removed
- **Dependency updates** — `octocrab` 0.51 → 0.54 (its GraphQL surface is
  guarded by the contract tests added in 0.17.0), `tokio` 1.53, `anyhow`
  1.0.104, `iocraft` 0.8.4, `moka` 0.12.16, plus security-driven bumps of
  `h2` and `crossbeam-epoch`; no functional changes, MSRV unchanged (1.95.0)
- **CI playbook v1.7 conformance** — workflow naming, concurrency groups,
  and action SHA pinning aligned across all workflows; Renovate groups
  improved with squash automerge and a 1st/15th schedule; `brew trust` added
  to the release workflow
- **Nightly Clippy compliance** — tests now use `assert_eq!(..., [])` instead
  of `assert!(...is_empty())` to satisfy the `clippy::assert_is_empty` lint;
  test-only change, no production code touched

## [0.17.0] - 2026-06-02

### Added

- **Matrix-job grouping in the run-detail sidebar** — new `group_matrix_jobs`
  boolean under `[actions]` (default: false). When enabled, jobs whose
  rendered names follow GitHub's auto-format `prefix (variant)` pattern and
  share a prefix with ≥1 sibling render under a rolled-up parent header, with
  variants indented beneath. Worst-case status icon and earliest→latest
  wall-clock duration on the parent. Only effective when the workflow omits
  the `name:` template, since GitHub strips the YAML job key from custom name
  strings; workflows using `name:` render flat as before
- **Linux musl builds + Windows binaries** — release artifacts now include
  statically-linked musl builds for Linux (amd64, arm64) and native binaries
  for Windows (amd64, arm64). All artifacts are attested
- **Dual license** — the project is now licensed under MIT OR Apache-2.0
- **GraphQL contract tests** — wiremock-based test per public GraphQL helper
  (8 total) guarding against silent deserialization shifts in the `octocrab`
  client, such as the 0.49.8 unwrap regression that bypassed every PR/issue
  fetch at runtime while unit tests still passed

### Fixed

- **GraphQL deserialization** — stopped double-unwrapping the response data
  field, which caused every PR and issue fetch to fail with "missing data
  field" after the `octocrab` 0.49.8 update
- **Windows release archive** — switched Windows runners from `zip` (which
  is not available in the bundled Git Bash on `windows-11-arm`) to `7z`, and
  disabled `fail-fast` in the release matrix so one platform failing no
  longer cancels the others

### Changed

- **CI playbook v1.1 conformance** — workflow naming, concurrency groups, job
  structure, action SHA pinning, and supply-chain hardening conventions applied
  uniformly across all workflows; release packaging consolidated
- **Compatibility matrix expanded** — now covers Linux (musl, amd64 + arm64),
  macOS, and Windows (amd64 + arm64)
- **`test_full.sh`** — pass `--locked` to all cargo invocations, add a CLI
  smoke test, and run an extra `--no-default-features` build
- Dependencies updated to latest patch and minor versions

### Security

- **GitHub App tokens scoped to required permissions** — without explicit
  `permission-*` inputs, `create-github-app-token` returned a token with all
  installation permissions. The homebrew job now requests only `contents`
  and `pull-requests`; the renovate job requests `contents`, `issues`,
  `pull-requests`, `workflows`, and `statuses`
- **Renovate `minimumReleaseAge: 3 days`** — delays adoption of newly
  published crate versions to reduce exposure to compromised releases. Also
  switched to a weekly Friday schedule

## [0.16.0] - 2026-04-24

### Added

- **`config` subcommand** — `gh-board config` dumps the final merged
  configuration as flat key=value pairs. Add `--show-origin` to prefix each
  entry with the file it comes from, mirroring `git config --show-origin`.
  Handles all merge rules (filter array replacement, repo_paths individual-key
  merge, theme file base+overlay) and tracks per-key provenance across layers

### Fixed

- **Repo picker ordering** — the repo picker now preserves the insertion order
  from config files. The `toml` crate was sorting keys alphabetically by
  default; enabling its `preserve_order` feature restores the intended order

## [0.15.0] - 2026-04-24

### Added

- **Repo picker filter** — the repo picker (`s`) now has a text input at the
  bottom for filtering repos by substring. Type to narrow the list, Up/Down to
  navigate, Enter to select, Esc to dismiss. The filter row is opt-in per
  overlay via `show_filter`; the workflow run disambiguation picker stays
  compact without it
- **Live job progress during watch** — new `watch_fetch_jobs` boolean under
  `[actions]` (default: false). When enabled, each watch poll also fetches
  job/step data so the sidebar updates live. Costs one extra REST call per poll
  per watched run
- **Actions sidebar metadata header** — the actions sidebar now shows a status
  pill badge (Success/Failure/In Progress/etc.), workflow name, event and
  branch info, triggering actor, created timestamp, and elapsed/duration
  display — matching the PR sidebar's design language
- **Elapsed/Duration display** — in-progress runs show `Elapsed: (43s)`,
  completed runs show `Duration: (6m20s)`, computed from `run_started_at`.
  Replaces the less useful "Updated" timestamp. The second date row label is
  now customisable via `SidebarMeta::updated_label`

### Fixed

- **Rate-limit counter frozen during watch** — the monotonic-decrease guard
  prevented updates from watch polls whose remaining count didn't strictly
  decrease, freezing the displayed counter. Removed the guard; the counter now
  always reflects the latest API response
- **Watch tick period doubling** — the watch tick interval now equals the
  configured poll interval (was `interval / 2`), with a 1-second tolerance in
  `due_entries` to absorb the delay between the tick firing and `mark_polled`
  recording the wall clock
- **Deep-link cross-repo mismatch** — jumping from a PR to its Actions run
  (`ctrl+]`) could land on the wrong repo's run when multiple repos shared a
  filter tab layout. The initial fast-path scan now checks the filter tab's
  resolved repo
- **Actions table blanking after mutations** — triggering a rerun or cancel
  replaced the filter data with an empty default, blanking the table for
  several seconds. Now sets `loading=true` on existing data so rows stay
  visible until the re-fetch completes
- **Per-item refresh after mutations** (PR #54) — mutations now refresh only
  the affected item in-place instead of refetching the entire filter tab
- **Rate-limit counter flickering** (PR #55) — prevented the counter from
  jumping around during bulk fetches (subsequently replaced by direct
  passthrough in this release)
- **Sidebar whitespace** — the tab bar View is now skipped entirely when no
  tabs are present, removing extra blank lines between the title and content

### Changed

- Bump patch dependencies (PR #57)
- Watch poll path now prefers the jobs response's rate limit over the run
  response when `watch_fetch_jobs` is enabled, since it is the most recent API
  call

## [0.14.0] - 2026-04-23

### Added

- **Mouse scroll wheel** — position-aware scroll wheel support across all six
  views. Scrolls the table or sidebar depending on mouse cursor position, 3
  rows per tick, without moving the selection cursor (clamped to visible range
  when scrolled off-screen)

### Changed

- Bump `tree-sitter-c` 0.24.1 → 0.24.2

## [0.13.0] - 2026-04-22

### Added

- **Ancestor directory config discovery** — config loading now walks parent
  directories above the Git root (up to `$HOME`), merging any `gh-board.toml`
  or `.gh-board.toml` found along the way. Merge order: global < farthest
  ancestor < nearest ancestor < project. This lets you place shared
  `repo_paths`, filters, or theme settings in a parent directory covering
  multiple repositories

### Changed

- Config loading refactored from two-source merge (global + local) to N-layer
  fold; `find_config_in` helper deduplicates file-name preference logic

### Security

- Bump `rustls-webpki` 0.103.12 → 0.103.13 (RUSTSEC-2026-0104: reachable
  panic in CRL parsing)
- Bump `unicode-segmentation` 1.13.1 → 1.13.2 (yanked crate)

## [0.12.0] - 2026-04-21

### Added

- **Repo picker** — press `s` to open a selection overlay listing all repos
  from `[repo_paths]`. The detected local repo appears first (marked with an
  anchor icon), followed by config entries in TOML insertion order. Selecting a
  repo sets it as the active scope; `S` then toggles between the selected repo
  and global as usual. Esc cancels
- **`repo_anchor` icon** — new icon field in all three presets (unicode: ⚓,
  nerdfont: nf-fa-anchor, ascii: @), overridable via `[theme.icons]`

### Changed

- **`repo_paths` uses `IndexMap`** — preserves TOML insertion order instead of
  random `HashMap` ordering. The generic `BuildHasher` parameter on
  `actions::local` functions is dropped as a result

## [0.11.1] - 2026-04-20

### Changed

- **MSRV bumped to 1.95.0** — enables `Duration::from_mins`, let-chains, and
  `#[expect]` lint attributes
- **Clippy suppression overhaul** — all 51 `#[allow(clippy::...)]` eliminated;
  25 unavoidable suppressions converted to `#[expect]` which errors if the lint
  no longer fires. Introduced color config structs (`SidebarColors`,
  `FooterColors`, `TabBarColors`, `TextInputColors`) and param bundles
  (`FooterContent`, `SidebarTabConfig`, `InputContext`, `RunContext`) to reduce
  argument counts. Extracted helpers from long functions: `handle_request` split
  into 35 per-variant async handlers, shared GraphQL extraction helpers,
  `handle_multiselect_input` replacing 4 duplicated assign/label input handlers,
  PR cell builders, alert detail formatters, sidebar visual layout, init wizard
  prompts
- **CI hardening** — install cargo-nextest via `taiki-e/install-action`
  (SHA-pinned) instead of curl; add `.config/nextest.toml` with ci profile; move
  poutine config to `.github/poutine.yml`; add `CODEOWNERS`; clippy with
  `--all-targets --all-features`; fix poutine-action pin to v1.1.4 for config
  discovery
- **Renovate** — switch to daily schedule, enable `platformAutomerge` and
  `automerge` on patch/minor updates

### Added

- **80 new unit tests** covering GraphQL extraction helpers, PR cell builders,
  alert detail formatters, table body row rendering, sidebar visual layout,
  scrollbar geometry, and init config generation
- **4 doc tests** for `Color::parse`, `RepoRef::full_name`,
  `RepoRef::from_full_name`, and `parse_github_url`

### Fixed

- Resolve nightly clippy lints (`duration_suboptimal_units`,
  `float_literal_f32_fallback`)
- Pin poutine-action to v1.1.4 (was v1.1.2) so `.github/poutine.yml` skip list
  is discovered — fixes 12 false-positive code scanning alerts

## [0.11.0] - 2026-04-15

### Added

- **Alerts view** — 6th view surfacing Dependabot, Code Scanning (CodeQL,
  zizmor, poutine, …), and Secret Scanning alerts via GitHub REST API. Two-level
  tree navigator groups by category and tool. Tabbed sidebar with severity pill,
  markdown-rendered summary, and category-specific detail tab (Remediation /
  Instances / Locations). Secret alert locations lazy-fetched on demand.
  Configured via `[[alerts_filters]]` with `@current` support. Yellow-themed
  footer color across all 25 builtin themes. Dedicated `[keybindings.alerts]`
  config section
- **Goto-view keybindings** (`1`–`6`) — jump directly to any view without
  cycling through `n`/`N`. Updates `previous_view` so `ctrl+t` returns to the
  origin
- **Sidebar resize** (`+`/`-`/`=`) — widen or narrow the sidebar by 5% per
  press, reset to config default with `=`. Width is shared across views and
  persists through sidebar toggle. Clamped to 15%–80%

## [0.10.3] - 2026-04-15

### Added

- **Config file discovery** — support `gh-board.toml` (without dot prefix)
  alongside `.gh-board.toml` for repo-local configuration

### Changed

- **CI hardening** — pin all actions to commit SHAs, least-privilege
  permissions, persist-credentials: false, template injection fixes, cache
  restricted to PRs, semver-only tag filter, 1-day artifact retention
- **Supply chain audits** — add reusable cargo-audit and ci-security workflows
  (zizmor + poutine), conditional on file changes and scheduled Tue/Fri
- **Release workflow** — replace ncipollo/release-action with gh CLI, add build
  provenance attestation via Sigstore
- **Secrets management** — replace PATs with GitHub App tokens for Homebrew and
  Renovate jobs, scoped to dedicated environments
- **Renovate config** — add pinDigests for GitHub Actions, set gitAuthor to
  graelo-ci-bot

## [0.10.2] - 2026-04-10

### Added

- **Cross-fork PRs** — checkout and worktree actions now work for PRs opened
  from forks; the fork owner is added as a named git remote using the user's
  preferred protocol (SSH/HTTPS) and the branch tracks the fork's remote

## [0.10.1] - 2026-03-24

### Changed

- **Dependencies** — bump deps (iocraft 0.8)

## [0.10.0] - 2026-03-24

### Added

- **Actions duration** — add duration column to workflow runs table

### Changed

- Bump dependencies
- Bump bump-homebrew-formula-action to v4

## [0.9.0] - 2026-03-21

### Added

- **Watch workflow run** — add watch mode for workflow runs with completion hook
  (`f4afa71`)
- **`{{.ConclusionEmoji}}` template variable** for watch keybinding templates
- **Granular CI/check status icons** — separate icons for running, skipped,
  cancelled, and action-required states

### Fixed

- Replace watched-run icon with `nf-seti-search`
- Adapt watch tick rate to configured poll interval
- Use `text.secondary` for queued CI/check status color

### Changed

- Use dashed line for row separators in tables
- Bump GitHub Actions to node24-compatible versions
- Bump dependencies

## [0.8.1] - 2026-03-20

### Changed

- **Config merging** — when both global and repo-local config exist, they are
  now merged recursively: local values override global per-key, missing keys
  fall back to global defaults, filter lists replace global only when non-empty,
  `repo_paths` from both configs are merged
- **Config fields wrapped in `Option<T>`** — all configuration fields now use
  `Option<T>` to distinguish between explicit values and missing defaults
- Keybindings merge across contexts via `KeybindingsConfig::merge()`

### Fixed

- App initialization to handle `Option<T>` config fields
- Engine initialization with `refetch_interval_minutes` fallback
- Stale docstring, imports, and test correctness in config modules
- Clippy warnings in config loader
- Preserve global settings when local config is partial

## [0.8.0] - 2026-03-08

### Added

- **Repo view** — worktree column, toggleable sidebar, files sidebar tab,
  JumpToPr action, all-repos mode with scope filtering
- **Per-item refresh** with combined GraphQL queries
- **Persistent logging** — always log warn+ to `~/.cache/gh-board/gh-board.log`
  (`--debug` lowers to debug level in `./debug.log`)
- **API rate-limit display** in footer, split by API pool (GraphQL vs REST)
- **Per-request timeout** to prevent hung HTTP calls from blocking refresh
- **Typed ActionFeedback** with icons and dedicated status slot in footer
- **Worktree creation** from branch view (`cfa64c0`)
- Pre-commit config for local checks

### Fixed

- Premature ephemeral tab on deep-link race
- Duplicate `FetchRunJobs` and missing repo refresh feedback
- Excessive GitHub API consumption from PR fetches
- False-positive 403 rate-limit detection
- Compare ahead/behind against origin instead of local default
- Propagate `rate_limit` in `IssueDetailFetched`
- Sticky refresh status message in repo view

### Changed

- Remap create-pr-from-branch from `p` to `P`; use `c` for checkout
- Always prompt for confirmation before worktree creation
- Consolidate `Request` enum variants, extract helpers, centralize rate-limit
  state

## [0.7.0] - 2026-02-28

### Added

- **`gh-board open <URL>`** — deep-link to PRs, issues, and actions runs
- **Worktree keybinding (`w`)** — create/open git worktree for PR branch
- **Auto-clone** — automatically clone repo when path is missing; new
  `auto_clone` option in `[github]` section

### Fixed

- Bypass moka cache for PR detail on refresh and after mutations
- Swap checkout/comment keys in PRs view
- Fetch remote branch before `git checkout`
- Improve error messages for failed branch checkout
- Use correct ref format for same-repo PRs in compare view

## [0.6.0] - 2026-02-27

### Added

- **GitHub emoji shortcodes** — expand shortcodes in commits and checks
- Wire all remaining hardcoded icons and actions status icons through
  `ResolvedIcons`
- Per-view accent color for scrollbar thumb

### Fixed

- Scope toggling for Actions view
- Sidebar scrollbar height estimation, scroll offset clamping, and content
  alignment
- Table column width clamping to prevent scrollbar occlusion
- Sort workflow groups and jobs alphabetically for stable display
- Align check duration columns in sidebar Checks tab
- Align file diff stats columns in sidebar Files tab
- Add missing actions footer color to all 25 builtin themes

### Changed

- Switch test runner to cargo-nextest

## [0.5.0] - 2026-02-25

### Added

- **Ephemeral tabs** for deep-linked repos in Actions view
- Duration columns and workflow grouping in sidebar checks

## [0.4.0] - 2026-02-24

### Added

- **Deep-link navigation** from PR checks to Actions run
- **Half-page scroll** (`HalfPageDown`/`HalfPageUp`) for sidebar paging
- **Help overlay** — two-column side-by-side layout
- Created/updated dates in sidebar overview tab
- Author+role moved from pill line to metadata section

### Fixed

- Skip branch update status for closed and merged PRs
- In-flight tracking for deep-link `FetchRunById` gate
- Account for row separator border in visible_rows calculation
- Normalize crossterm legacy ctrl+bracket key mapping

## [0.3.0] - 2026-02-23

### Added

- **GitHub Actions view** — workflow runs with sidebar, rerun, and cancel
- **Label assignment** with multiselect and autocomplete (`L` key)
- **Assignee multiselect dialog** replacing text-based input
- **`@current` sentinel** for `ActionsFilter.repo`
- REST rate limit extraction for Actions and Notifications
- `MergedBindings::resolve()` wired into all five views
- Title column truncation with ellipsis

### Fixed

- Sidebar job-fetch under workflow nav filter
- Missing universal keybindings `r`, `R`, `y` in actions view
- GHE support: use per-filter host in `FetchRunJobs`

### Changed

- Confirmations migrated to `y`/`n` `InputMode::Confirm`
- Remove ctrl+c quit; use ctrl+x for cancel_run
- Swap actions/repo footer colors

## [0.2.0] - 2026-02-21

### Added

- **Configurable background prefetch** for PR details
- **Branch update status** in PR table and sidebar
- **Commit check status** in PR sidebar Commits tab
- **24 builtin themes** and interactive `init` wizard
- **Background refresh** for issues and notifications
- **Rate-limit monitoring** re-added
- Labels/collaborators autocomplete via engine
- Mark notification as done
- Notification `-reason:` exclusion filter syntax
- `R` keybinding to refresh all filters

### Fixed

- Bypass cache and honour configured refresh interval
- Register background refresh once at mount
- Always-visible footer with API rate limit display for notifications
- Expand tilde in `repo_paths`
- Convert API URLs to HTML URLs for notification `o` shortcut
- Decouple poll period from refresh interval
- Use wall-clock time for refresh due-check
- Re-register background refresh when scope changes
- Skip prefetch of detail for closed and merged PRs

### Changed

- Restructure config with `[github]` and `[defaults]` sections
- Backend-frontend split into engine/views architecture
- Plain binaries added to release for `gh extension install`

## [0.1.0] - 2026-02-17

Initial release — terminal dashboard for GitHub pull requests, issues, and
notifications with configurable filters, themes, and keybindings.

[Unreleased]: https://github.com/graelo/gh-board/compare/v0.19.0...HEAD
[0.19.0]: https://github.com/graelo/gh-board/compare/v0.18.5...v0.19.0
[0.18.5]: https://github.com/graelo/gh-board/compare/v0.18.4...v0.18.5
[0.18.4]: https://github.com/graelo/gh-board/compare/v0.18.3...v0.18.4
[0.18.3]: https://github.com/graelo/gh-board/compare/v0.18.2...v0.18.3
[0.18.2]: https://github.com/graelo/gh-board/compare/v0.18.1...v0.18.2
[0.18.1]: https://github.com/graelo/gh-board/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/graelo/gh-board/compare/v0.17.4...v0.18.0
[0.17.4]: https://github.com/graelo/gh-board/compare/v0.17.3...v0.17.4
[0.17.3]: https://github.com/graelo/gh-board/compare/v0.17.2...v0.17.3
[0.17.2]: https://github.com/graelo/gh-board/compare/v0.17.1...v0.17.2
[0.17.1]: https://github.com/graelo/gh-board/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/graelo/gh-board/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/graelo/gh-board/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/graelo/gh-board/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/graelo/gh-board/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/graelo/gh-board/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/graelo/gh-board/compare/v0.11.1...v0.12.0
[0.11.1]: https://github.com/graelo/gh-board/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/graelo/gh-board/compare/v0.10.3...v0.11.0
[0.10.3]: https://github.com/graelo/gh-board/compare/v0.10.2...v0.10.3
[0.10.2]: https://github.com/graelo/gh-board/compare/v0.10.1...v0.10.2
[0.10.1]: https://github.com/graelo/gh-board/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/graelo/gh-board/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/graelo/gh-board/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/graelo/gh-board/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/graelo/gh-board/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/graelo/gh-board/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/graelo/gh-board/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/graelo/gh-board/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/graelo/gh-board/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/graelo/gh-board/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/graelo/gh-board/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/graelo/gh-board/releases/tag/v0.1.0
