# Personas

These are the people docov is for and the people who work on it, written down so a change can be checked against the person it reaches. Each one links the docs, tests and checks behind what it says. When a change adds a way to run docov, a flag or a check someone here would notice, update their persona in the same pull request.

## How the layers work

Personas build on each other. The base for users is the [CLI user](#cli-user), who runs docov on a JavaScript or TypeScript project. Every other user persona builds on them and lists only what it adds. Contributors have their own base, the [contributor](#contributor).

## The tables

Each persona has a one-row table right under its heading:

- **Builds on**: links to the personas it builds on, or `(base)`.
- **Uses**: the ways of running docov it adds, from npm, Cargo, LSP, Action and pre-commit, in that order, or `(inherited only)` when it adds none. It leaves out what it gets from a persona it builds on, which the matrix marks `inherited`. For a contributor, Uses names the parts they work on, or `(none)`.
- **Areas**: the paths in this repository whose changes reach this persona, or `(none)`. A folder ends in `/` and holds everything under it. A persona lists only its own areas, since a review as it also reads the personas it builds on.

Each persona also has an `**Ask of a change**` list. A bullet that starts `Blocks: ` names something a change must not do to this persona, and one that starts `Note: ` something a review should mention. Each says what guards it, or that nothing checks it yet. A `**Words**` table maps what the persona says to what docov's docs say.

The tables are the source of truth, and the matrix and the areas table below are written from them. Edit a table, then run `DOCOV_BLESS=1 cargo test --test docs`. That test fails when either block is stale, an area isn't a path in the repository, a Builds on link isn't a persona, Uses names something else or something inherited, a Words term isn't in the README or docs/, or an Ask of a change bullet starts any other way ([personas.rs](tests/docs/personas.rs)).

<!-- matrix: written by tests/docs.rs from the tables below: run `DOCOV_BLESS=1 cargo test --test docs` -->

| Persona | Builds on | npm | Cargo | LSP | Action | pre-commit |
| --- | --- | --- | --- | --- | --- | --- |
| [CLI user](#cli-user) | (base) | yes |  |  |  |  |
| [Rust user](#rust-user) | [CLI user](#cli-user) | inherited | yes |  |  |  |
| [Editor user](#editor-user) | [CLI user](#cli-user) | inherited |  | yes |  |  |
| [CI user](#ci-user) | [CLI user](#cli-user) | inherited |  |  | yes | yes |
| [Downstream package at 100%](#downstream-package-at-100) | [CLI user](#cli-user) | inherited |  |  |  |  |
| [Ecosystem package maintainer](#ecosystem-package-maintainer) | [CLI user](#cli-user) | inherited |  |  |  |  |
| [Node.js contributor](#nodejs-contributor) | [CLI user](#cli-user) | inherited |  |  |  |  |
| [Contributor](#contributor) | (base) |  |  |  |  |  |
| [First-time contributor](#first-time-contributor) | [Contributor](#contributor) |  |  |  |  |  |
| [Maintainer](#maintainer) | [Contributor](#contributor) | yes | yes | yes | yes | yes |

<!-- end of matrix -->

<!-- areas: written by tests/docs.rs from the tables below: run `DOCOV_BLESS=1 cargo test --test docs` -->

| Area | Personas |
| --- | --- |
| [`.github/`](.github/) | [Maintainer](#maintainer) |
| [`.github/workflows/build.yml`](.github/workflows/build.yml) | [Node.js contributor](#nodejs-contributor) |
| [`.github/workflows/release.yml`](.github/workflows/release.yml) | [Ecosystem package maintainer](#ecosystem-package-maintainer) |
| [`.node-version`](.node-version) | [First-time contributor](#first-time-contributor) |
| [`.npmrc`](.npmrc) | [Maintainer](#maintainer) |
| [`.pre-commit-hooks.yaml`](.pre-commit-hooks.yaml) | [CI user](#ci-user) |
| [`Cargo.lock`](Cargo.lock) | [Rust user](#rust-user) |
| [`Cargo.toml`](Cargo.toml) | [Rust user](#rust-user) |
| [`README.md`](README.md) | [First-time contributor](#first-time-contributor) |
| [`action.yml`](action.yml) | [CI user](#ci-user) |
| [`action/`](action/) | [CI user](#ci-user) |
| [`build.rs`](build.rs) | [Rust user](#rust-user) |
| [`deny.toml`](deny.toml) | [Maintainer](#maintainer) |
| [`docov-baseline.schema.json`](docov-baseline.schema.json) | [CI user](#ci-user) |
| [`docov.schema.json`](docov.schema.json) | [CLI user](#cli-user) |
| [`docs/`](docs/) | [CLI user](#cli-user) |
| [`fuzz/`](fuzz/) | [Maintainer](#maintainer) |
| [`harden-decisions.json`](harden-decisions.json) | [Maintainer](#maintainer) |
| [`npm/docov/`](npm/docov/) | [CLI user](#cli-user), [Ecosystem package maintainer](#ecosystem-package-maintainer) |
| [`npm/docov/package.json`](npm/docov/package.json) | [Node.js contributor](#nodejs-contributor) |
| [`package.json`](package.json) | [First-time contributor](#first-time-contributor) |
| [`rust-toolchain.toml`](rust-toolchain.toml) | [First-time contributor](#first-time-contributor) |
| [`src/check/`](src/check/) | [CLI user](#cli-user) |
| [`src/collect/`](src/collect/) | [CLI user](#cli-user) |
| [`src/config.rs`](src/config.rs) | [CLI user](#cli-user) |
| [`src/feature/`](src/feature/) | [CLI user](#cli-user) |
| [`src/feature/baseline.rs`](src/feature/baseline.rs) | [CI user](#ci-user) |
| [`src/feature/changed.rs`](src/feature/changed.rs) | [CI user](#ci-user) |
| [`src/feature/commonjs_members.rs`](src/feature/commonjs_members.rs) | [Node.js contributor](#nodejs-contributor) |
| [`src/feature/complete.rs`](src/feature/complete.rs) | [Downstream package at 100%](#downstream-package-at-100) |
| [`src/feature/diff.rs`](src/feature/diff.rs) | [CI user](#ci-user) |
| [`src/feature/examples.rs`](src/feature/examples.rs) | [Downstream package at 100%](#downstream-package-at-100) |
| [`src/feature/exports.rs`](src/feature/exports.rs) | [Ecosystem package maintainer](#ecosystem-package-maintainer) |
| [`src/feature/max_undocumented.rs`](src/feature/max_undocumented.rs) | [Downstream package at 100%](#downstream-package-at-100) |
| [`src/feature/release_tags.rs`](src/feature/release_tags.rs) | [Downstream package at 100%](#downstream-package-at-100) |
| [`src/feature/report_unused_ignores.rs`](src/feature/report_unused_ignores.rs) | [Downstream package at 100%](#downstream-package-at-100) |
| [`src/feature/stdin_filename.rs`](src/feature/stdin_filename.rs) | [Editor user](#editor-user) |
| [`src/feature/threshold.rs`](src/feature/threshold.rs) | [CI user](#ci-user) |
| [`src/feature/tsdoc_config.rs`](src/feature/tsdoc_config.rs) | [Downstream package at 100%](#downstream-package-at-100) |
| [`src/feature/types.rs`](src/feature/types.rs) | [Downstream package at 100%](#downstream-package-at-100) |
| [`src/jsdoc.rs`](src/jsdoc.rs) | [Node.js contributor](#nodejs-contributor) |
| [`src/lib.rs`](src/lib.rs) | [Rust user](#rust-user) |
| [`src/lsp.rs`](src/lsp.rs) | [Editor user](#editor-user) |
| [`src/lsp/`](src/lsp/) | [Editor user](#editor-user) |
| [`src/public.rs`](src/public.rs) | [Ecosystem package maintainer](#ecosystem-package-maintainer) |
| [`src/report/`](src/report/) | [CLI user](#cli-user) |
| [`src/report/github.rs`](src/report/github.rs) | [CI user](#ci-user) |
| [`src/report/markdown.rs`](src/report/markdown.rs) | [CI user](#ci-user) |
| [`src/report/unix.rs`](src/report/unix.rs) | [Editor user](#editor-user) |
| [`tools/`](tools/) | [Maintainer](#maintainer) |
| [`tools/check.sh`](tools/check.sh) | [First-time contributor](#first-time-contributor) |
| [`tools/lint.sh`](tools/lint.sh) | [First-time contributor](#first-time-contributor) |

<!-- end of areas -->

## Reviewing a change as a persona

A pull request can be reviewed as each persona it reaches, one reviewer per persona.

1. Pick the personas whose areas hold a file it changes. This prints them, one per line:

   ```sh
   DOCOV_PERSONAS_PICK="$(gh pr diff <n> --name-only)" cargo test -q --test docs pick_prints -- --nocapture
   ```

   On a branch, `git diff --name-only origin/main...` gives the files instead. The [contributor](#contributor) reviews every pull request too.

2. Give each reviewer that persona's section, the sections of the personas it builds on (the matrix lists them), and this section.
3. Review only as that persona. Check the change against its Ask of a change, and say nothing about what it leaves alone.
4. Report each finding with:
   - the persona
   - the Ask of a change bullet it fails, or "new" when none covers it
   - the file and line, as a link
   - Blocks or Note
   - what to change

Findings go back to the person running the review. They aren't posted on the pull request.

## People who use docov

### CLI user

| Builds on | Uses | Areas |
| --- | --- | --- |
| (base) | npm | src/collect/, src/check/, src/feature/, src/report/, src/config.rs, docov.schema.json, docs/, npm/docov/ |

Someone with a JavaScript or TypeScript project who wants to know how much of its API has doc comments and what to document next. They install `@docov/cli` as a devDependency and run `npx docov` ([Install](README.md#install), [Quickstart](README.md#quickstart)). Every user persona below can do what this one does.

**Comes to**

- One number for the project, and a `path:line:column` for each undocumented item, which their editor opens ([Quickstart](README.md#quickstart)).
- No build step: docov parses TypeScript, JSX, ES modules and CommonJS as they are.
- A threshold, so the number can fail a script ([Fail CI under a threshold](README.md#fail-ci-under-a-threshold)).
- `--fix` stubs for the gaps ([Fill gaps](README.md#fill-gaps-with---fix)).

**Worries**

- A count that's off. Every file has to parse, since a partial one would undercount ([Quickstart](README.md#quickstart)).
- The npm package not having a binary for their machine ([docov.cjs](npm/docov/bin/docov.cjs)).

**Ask of a change**

- Blocks: Does it change which items count, or how, without the README's [How coverage is counted](README.md#how-coverage-is-counted) saying so? Guarded by the scans checked against a model of generated modules in [props.rs](tests/props.rs) and by [cli.rs](tests/cli.rs).
- Blocks: Does docov stop exiting 0 when every gate passes, 1 when one fails and 2 when it can't read a file or the config? Guarded by `coverage_under_the_threshold_fails` and `bad_configs_and_files_fail_with_their_paths` in [cli.rs](tests/cli.rs).
- Blocks: Does a flag, config key or format change without its reference page? Guarded by [docs.rs](tests/docs.rs), which writes [docs/](docs/) from the code.
- Note: Does a docov.json that loads today stop loading, or a key change what it means? The checked-in [docov.schema.json](docov.schema.json) shows it in the diff (`the_checked_in_schema_is_current` in [cli.rs](tests/cli.rs)), and nothing else checks it.
- Note: Does the launcher stop saying what to do when its platform package is missing? Guarded by [launcher.test.mjs](npm/launcher.test.mjs).

**Leaves alone**

- How docov runs in CI or a hook, which the [CI user](#ci-user) covers.
- The editor, which the [editor user](#editor-user) covers.

**Words**

| They say | docov says |
| --- | --- |
| "missing docs", "undocumented function" | undocumented item |
| "doc coverage", "score" | coverage |
| "minimum", "min coverage" | threshold |
| "skip this one" | `docov-ignore` |
| "settings file" | `docov.json` |
| "lint rule" | doc check |

### Rust user

| Builds on | Uses | Areas |
| --- | --- | --- |
| [CLI user](#cli-user) | Cargo | Cargo.toml, Cargo.lock, build.rs, src/lib.rs |

Someone who installs docov with `cargo install docov` instead of npm: a Rust developer on a team with a JavaScript front end, or someone on a platform with no prebuilt binary, who then points the npm launcher at their build with `DOCOV_BINARY` ([Install](README.md#install), [docov.cjs](npm/docov/bin/docov.cjs)).

**Comes to**

- A build from source on stable Rust, at Cargo.toml's `rust-version` or newer.

**Worries**

- A release that needs a newer Rust than `rust-version` says.
- A crate on crates.io missing a file the build needs, since Cargo.toml's `exclude` leaves out the npm, Action and fuzz files.

**Ask of a change**

- Blocks: Does the packaged crate stop building with `rust-version`'s Rust? Guarded by the `msrv` job in [ci.yml](.github/workflows/ci.yml), which runs `cargo package` with it.
- Blocks: Does a public item in the crate lose its docs? Guarded by `missing_docs` in [Cargo.toml](Cargo.toml) and clippy and rustdoc with `-D warnings` in [lint.sh](tools/lint.sh).
- Note: Does it raise `rust-version` past what oxc needs? Nothing checks this yet.

**Leaves alone**

- The crate's library API. The README offers docov as a command, not a library.

**Words**

| They say | docov says |
| --- | --- |
| "build it myself" | `cargo install docov` |
| "point npx at my binary" | `DOCOV_BINARY` |

### Editor user

| Builds on | Uses | Areas |
| --- | --- | --- |
| [CLI user](#cli-user) | LSP | src/lsp.rs, src/lsp/, src/feature/stdin_filename.rs, src/report/unix.rs |

Someone who wants undocumented items marked as they type. They run `docov lsp` from Neovim, Helix or another editor with a generic LSP client. VS Code needs an extension, and there isn't one ([Use it in an editor](README.md#use-it-in-an-editor)).

**Comes to**

- A diagnostic at each undocumented item and each doc check finding, from the unsaved text, with the config `docov` would use for that file.
- A code action that writes the stub `--fix` would.

**Worries**

- The editor slowing down. The server keeps each file's config until a file it came from changes ([Use it in an editor](README.md#use-it-in-an-editor)).
- The server and the command line disagreeing about the same file.

**Ask of a change**

- Blocks: Does the server report a file differently from `docov` with the same config, or report a file the config leaves out? Guarded by the language server properties in [lsp.rs](tests/props/lsp.rs).
- Blocks: Can some sequence of an editor's messages crash the server? Guarded by the `lsp` fuzz target in [fuzz/](fuzz/fuzz_targets/lsp.rs), run weekly by [scheduled.yml](.github/workflows/scheduled.yml) and on a pull request that changes `fuzz/`.
- Note: Does it read a config or the module graph again on every edit instead of keeping it until a file it came from changes? Nothing checks this yet.

**Leaves alone**

- Report formats other than `unix`, which an editor's problem matcher reads.

**Words**

| They say | docov says |
| --- | --- |
| "squiggle", "warning" | diagnostic |
| "quick fix" | code action |
| "LSP" | language server |

### CI user

| Builds on | Uses | Areas |
| --- | --- | --- |
| [CLI user](#cli-user) | Action, pre-commit | action.yml, action/, .pre-commit-hooks.yaml, src/report/github.rs, src/report/markdown.rs, src/feature/baseline.rs, src/feature/changed.rs, src/feature/diff.rs, src/feature/threshold.rs, docov-baseline.schema.json |

Someone holding a project's docs to a number in CI, with the GitHub Action or the pre-commit hook. They add `uses: cutenode/docov@vX.Y.Z` with a threshold and maybe `comment: true`, or the hook to `.pre-commit-config.yaml` ([Fail CI under a threshold](README.md#fail-ci-under-a-threshold), [Check before each commit](README.md#check-before-each-commit)).

**Comes to**

- Annotations on each undocumented item, the report in the job summary, and one comment on the pull request kept up to date.
- A trend on a data branch, and a badge.
- A baseline or `--diff-threshold` for a project that's far from documented ([Ratchet coverage up](README.md#ratchet-coverage-up), [Cover only what changed](README.md#cover-only-what-changed)).

**Worries**

- Permissions. `comment` needs `pull-requests: write` and only warns from a fork, and `data-branch` needs `contents: write`.
- A pinned action running a docov other than the one it shipped with ([docov.sh](action/docov.sh)).

**Ask of a change**

- Blocks: Does an annotation, or a gate's failure line, change shape? Guarded by `github_actions_get_annotations_after_the_text` and `each_line_of_a_gate_is_an_annotation_of_its_own` in [cli.rs](tests/cli.rs).
- Blocks: Does the hook install a docov other than this version? Guarded by `the_pre_commit_hook_installs_this_version` in [cli.rs](tests/cli.rs).
- Blocks: Does a baseline written by one release stop matching items in the next? Guarded by `a_baseline_keys_items_by_path_kind_and_name` in [cli.rs](tests/cli.rs).
- Blocks: Does the Action stop running on Linux, macOS or Windows runners? Guarded by the `action` job in [ci.yml](.github/workflows/ci.yml).
- Note: Does the Action fail a fork's pull request over the comment, where it only warns today? Nothing checks this yet.
- Note: Does it need a permission the README's input table doesn't name? Nothing checks this yet.

**Leaves alone**

- The text report's colors and layout, which a terminal reader cares about.

**Words**

| They say | docov says |
| --- | --- |
| "PR comment" | `comment` |
| "check annotations" | annotations |
| "known gaps", "allowlist" | baseline |
| "only new code" | `--diff-threshold` |

### Downstream package at 100%

| Builds on | Uses | Areas |
| --- | --- | --- |
| [CLI user](#cli-user) | (inherited only) | src/feature/complete.rs, src/feature/examples.rs, src/feature/types.rs, src/feature/release_tags.rs, src/feature/tsdoc_config.rs, src/feature/report_unused_ignores.rs, src/feature/max_undocumented.rs |

A package that fails its own lint on anything under 100%. [nodevu](https://github.com/cutenode/nodevu) is one: it pins `@docov/cli` to an exact version in its devDependencies, and its [docov.jsonc](https://github.com/cutenode/nodevu/blob/main/docov.jsonc) sets every threshold to 100, `maxUndocumented` to 0, `scope` to `all` and 15 doc checks to `error`.

**Comes to**

- Every figure docov has held at 100: coverage, complete, examples, types and release tags.
- Doc checks at `error`, with a `tsdoc.json` for its own tags.

**Worries**

- A docov release turning its lint red. Any new finding fails it, so each bump of `@docov/cli` is a change of its own.

**Ask of a change**

- Blocks: Does a doc check start flagging a block it passed before, outside a `fix(check)` or `feat(check)` commit the release notes list? Guarded by the passing examples in [tests/fixtures/checks/](tests/fixtures/checks/) that [checks.rs](tests/docs/checks.rs) runs. The commit type isn't checked.
- Blocks: Does an item start counting that didn't, under a config that doesn't ask for it? Guarded by [props.rs](tests/props.rs) and [cli.rs](tests/cli.rs).
- Note: Does it turn a doc check or a figure on by default? Checks are off until `rules` turns them on ([checks.md](docs/checks.md)), and nothing checks that a new one is.
- Note: Does the release need a bump in nodevu to keep its lint green? Nothing checks this yet.

**Clashes with**

- [CLI user](#cli-user), who wants a check to find more. Every new finding is a red build here.

**Leaves alone**

- Thresholds under 100 and baselines, which it doesn't use.

**Words**

| They say | docov says |
| --- | --- |
| "fully documented" | `completeThreshold` |
| "every export has an example" | `examplesThreshold` |
| "unknown tag" | `tsdoc-tags` |

### Ecosystem package maintainer

| Builds on | Uses | Areas |
| --- | --- | --- |
| [CLI user](#cli-user) | (inherited only) | npm/docov/, src/public.rs, src/feature/exports.rs, .github/workflows/release.yml |

Modelled on [Jordan Harband (ljharb)](https://github.com/ljharb)'s public positions, each linked below. Someone who maintains many npm packages, most of which declare `engines` back to Node 0.4 ([nvm#651](https://github.com/nvm-sh/nvm/issues/651#issuecomment-85259817), [resolve#222](https://github.com/browserify/resolve/issues/222#issuecomment-1399327610)). They read docov as one more devDependency and as a package on npm.

**Comes to**

- A package that keeps its promises: semver breaks only in a major, and `engines` says where it works.
- A way to see what a package's public API is, which for them is every file reachable in it.

**Pushes for**

- Treating a dropped Node version as a breaking change: "dropping support for a platform version is always a breaking change" ([semver#708](https://github.com/semver/semver/issues/708#issuecomment-854908566)), and "Changing engines in a way that reduces support is a breaking change" ([expressjs/discussions#286](https://github.com/expressjs/discussions/issues/286#issuecomment-2417524973)).
- Always declaring `engines`, and bumping it only with a major ([expressjs/discussions#286](https://github.com/expressjs/discussions/issues/286#issuecomment-2597007523)).
- CI that matches `engines`, and tests the first and the latest release of each line: "if you support `^18`, then CI should at least test `~18.0` as well as `18`" ([expressjs/discussions#286](https://github.com/expressjs/discussions/issues/286#issuecomment-2433660712)).
- `^` ranges in a package's dependencies, with the lockfile in the app doing the pinning ([npm/cli#7085](https://github.com/npm/cli/issues/7085#issuecomment-1856329117), [npm/cli#7085](https://github.com/npm/cli/issues/7085#issuecomment-1858119979)).
- The `latest` dist-tag only on the truly latest version, which his [safe-publish-latest](https://github.com/ljharb/safe-publish-latest#usage) enforces.

**Pushes back on**

- Adding `exports` to a package that had none: "Adding "exports" is almost always a breaking change, unless you preserve every possible entry point" ([resolve#222](https://github.com/browserify/resolve/issues/222#issuecomment-643416608)).

**Ask of a change**

- Blocks: Does it narrow `@docov/cli`'s `engines` in a release a `^` range would install? Dropping a Node version is breaking, even one that's out of support. Nothing checks this yet: the `launcher-lts` job in [ci.yml](.github/workflows/ci.yml) says to raise both when Node 22 ends.
- Blocks: Does it add `exports` to `@docov/cli` without keeping `bin/docov.cjs` reachable? Nothing checks this yet.
- Note: Does CI test only the latest Node 22 where `engines` allows 22.0? The `launcher-lts` job in [ci.yml](.github/workflows/ci.yml) runs `node-version: 22`, the latest 22.x.
- Note: Does `--scope public` miss files a deep `require` reaches in a package with no `exports`? He counts "everything reachable inside it" as public API ([enzyme#2518](https://github.com/enzymejs/enzyme/issues/2518#issuecomment-1153927012)), and [public.rs](src/public.rs) follows `main`, `module` and `types` there. Guarded by `the_public_scope_follows_the_package_entry_points` in [cli.rs](tests/cli.rs).
- Note: Does a maintenance release take npm's `latest` tag? [release.yml](.github/workflows/release.yml) passes uppt the `npm-tag` that uppt sets for maintenance lines. Nothing here checks a prerelease's tag.

**Clashes with**

- [Downstream package at 100%](#downstream-package-at-100), whose exact pin on `@docov/cli` he'd write as `^`, leaving the version to the lockfile ([npm/cli#7085](https://github.com/npm/cli/issues/7085#issuecomment-1858119979)).

**Leaves alone**

- docov's Rust code and its Rust dependencies, which don't reach npm.

**Words**

| They say | docov says |
| --- | --- |
| "entrypoints" | entry point |
| "public API" | `public` |
| "engines" | `engines` |

### Node.js contributor

| Builds on | Uses | Areas |
| --- | --- | --- |
| [CLI user](#cli-user) | (inherited only) | npm/docov/package.json, src/feature/commonjs_members.rs, src/jsdoc.rs, .github/workflows/build.yml |

Someone who contributes to [nodejs/node](https://github.com/nodejs/node). Node's `lib/` is CommonJS with JSDoc, linted by `eslint-plugin-jsdoc`'s recommended rules with `jsdoc/require-jsdoc` off and `jsdoc/require-returns` and `jsdoc/check-tag-names` at `error` ([eslint.config.mjs](https://github.com/nodejs/node/blob/main/eslint.config.mjs)). Its API docs are hand-written Markdown in `doc/api/`, one page per `lib/` module ([api-documentation.md](https://github.com/nodejs/node/blob/main/doc/contributing/api-documentation.md#writing-documentation)).

**Comes to**

- Seeing how much of `lib/` has JSDoc, which Node's lint doesn't ask for, with `jsdoc/require-jsdoc` off.
- A tool that runs on every Node line still maintained. Node 22, 24 and 26 are LTS lines today ([release schedule](https://github.com/nodejs/Release#release-schedule)).

**Pushes for**

- Few tooling dependencies. Node keeps tools like ESLint in `tools/` with their own package.json ([tools/eslint](https://github.com/nodejs/node/blob/main/tools/eslint/package.json)), and patches to what's in `deps/` and `tools/` go to those projects, not to Node ([Dependencies](https://github.com/nodejs/node/blob/main/doc/contributing/pull-requests.md#dependencies)).
- Results that agree with the JSDoc lint Node already runs.
- Binaries for the platforms Node ships on. Its tier 1 platforms include Linux x64, Windows x64 and macOS arm64 ([Platform list](https://github.com/nodejs/node/blob/main/BUILDING.md#platform-list)).

**Ask of a change**

- Blocks: Does `@docov/cli` stop running on a Node line that's still maintained? Guarded by the `launcher-lts` job in [ci.yml](.github/workflows/ci.yml) on Node 22.
- Blocks: Does it drop a prebuilt binary for a platform Node ships on? Guarded by the targets in [build.yml](.github/workflows/build.yml), which [lint.sh](tools/lint.sh) runs clippy for.
- Note: Does it add a runtime dependency or an install script to `@docov/cli`, which has neither? Nothing checks this yet.
- Note: Does `require-returns` or `tsdoc-tags` disagree with `jsdoc/require-returns` or `jsdoc/check-tag-names` on the same block? Nothing checks this yet: [jsdoc-oracle.sh](tools/jsdoc-oracle.sh) compares with jsdoc, not `eslint-plugin-jsdoc`.
- Note: Does it stop counting `module.exports = { ... }` members the way `lib/` exports them? Guarded by `commonjs_members_count_prototype_and_this_assignments` in [cli.rs](tests/cli.rs).

**Leaves alone**

- `doc/api/`, which is Markdown and not JSDoc.
- Node's own commit and landing rules, which are for Node's repository.

**Words**

| They say | docov says |
| --- | --- |
| "JSDoc lint" | doc check |
| "module.exports" | CommonJS |

## People who contribute

Read a change as each of these people to see who it helps and who it costs. They come from what the README's [Working on it](README.md#working-on-it), the checks and CI ask of contributors.

### Contributor

| Builds on | Uses | Areas |
| --- | --- | --- |
| (base) | (none) | (none) |

Anyone who opens a pull request. Every contributor persona below builds on this one.

**Every pull request**

- The [template](.github/pull_request_template.md) filled in, with the personas it reaches.
- Conventional commit subjects, which the release PR's changelog is built from.
- Full coverage of lines, functions and regions in `src/`.
- `tools/check.sh` run first, which is what CI runs.
- docs/, the README's examples and this file regenerated with `DOCOV_BLESS=1 cargo test --test docs` when they change.
- A new feature, format or check as one new file in `src/feature/`, `src/report/` or `src/check/`, which `build.rs` registers.

The rest are in [Working on it](README.md#working-on-it).

**Ask of a change**

- Blocks: Does it leave a line, function or region of `src/` uncovered? Guarded by `cargo coverage` in [config.toml](.cargo/config.toml), which [coverage.sh](tools/coverage.sh) runs.
- Blocks: Does it leave docs/, the README's `console` examples or this file's areas table stale? Guarded by [docs.rs](tests/docs.rs).
- Blocks: Does a new doc check come without a failing and a passing example in `tests/fixtures/checks/<rule-id>/`? Guarded by [checks.rs](tests/docs/checks.rs).
- Blocks: Does it break on Windows, whose paths use the other separator? Guarded by the lint, coverage and action jobs on three OSes in [ci.yml](.github/workflows/ci.yml).
- Note: Is a commit subject not a Conventional Commit? Nothing checks this yet, and the release PR's changelog misses it.
- Note: Does the pull request leave out the personas it reaches? Nothing checks this yet.

**Leaves alone**

- Format and lint findings that rustfmt, clippy, oxfmt and oxlint already settle.

### First-time contributor

| Builds on | Uses | Areas |
| --- | --- | --- |
| [Contributor](#contributor) | (none) | README.md, tools/check.sh, tools/lint.sh, rust-toolchain.toml, .node-version, package.json |

**Stake**

- Landing one fix without learning the whole toolchain first.

**Pushes for**

- Fewer tools to install. The checks need cargo-nextest and cargo-llvm-cov, and [lint.sh](tools/lint.sh) runs ten more where they're installed.
- Failures that say what to run, the way a stale doc says `DOCOV_BLESS=1 cargo test --test docs`.

**Pushes back on**

- Full region coverage on a one-line fix.

**Clashes with**

- [Maintainer](#maintainer), who keeps every check required.

**Ask of a change**

- Note: Does a new linter in [lint.sh](tools/lint.sh) fail when it isn't installed, where the others skip unless `REQUIRE_LINTERS` is set? Nothing checks this yet.
- Note: Does the check need a tool the README's [Working on it](README.md#working-on-it) doesn't name? Nothing checks this yet.
- Note: Does a new failure not say what to run to fix it? Nothing checks this yet.

**Leaves alone**

- Whether a small fix should have been a bigger one.

### Maintainer

| Builds on | Uses | Areas |
| --- | --- | --- |
| [Contributor](#contributor) | npm, Cargo, LSP, Action, pre-commit | .github/, tools/, deny.toml, harden-decisions.json, .npmrc, fuzz/ |

The one code owner, who reviews every pull request ([CODEOWNERS](.github/CODEOWNERS)) and cuts the releases.

**Stake**

- Keeping crates.io, npm, the Action and the hook on the same version, and nodevu green after each release.

**Pushes for**

- Releases through uppt's release PR, with trusted publishing and no registry tokens ([Working on it](README.md#working-on-it)).
- Slow suites on a schedule, not on every pull request.

**Pushes back on**

- A pull request that skips the [contributor](#contributor)'s rules.

**Ask of a change**

- Blocks: Does Cargo.toml's version drift from `npm/docov/package.json`'s? Guarded by [lint.sh](tools/lint.sh).
- Blocks: Does the npm config fall short of harden's moderate level plus [harden-decisions.json](harden-decisions.json)? Guarded by [lint.sh](tools/lint.sh).
- Blocks: Does a packed npm package fail publint, or fail to install and run? Guarded by [npm-pack-check.sh](tools/npm-pack-check.sh).
- Note: Does a new job in [ci.yml](.github/workflows/ci.yml) go unlisted in the `ci` job's `needs`, so branch protection doesn't wait for it? Nothing checks this yet.
- Note: Does it put fuzzing, random Hegel runs or online link checks on every pull request instead of in [scheduled.yml](.github/workflows/scheduled.yml)? Nothing checks this yet.

**Leaves alone**

- What the contributor personas above already ask, unless one of them got it wrong.
