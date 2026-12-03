# Releasing spraypaint

A release is one command, run by the repository owner. It bumps both crates to
the same version, commits, publishes `spraypaint-macros` and then `spraypaint`,
tags the commit `vX.Y.Z` and pushes. The configuration is in `release.toml`
and in `[package.metadata.release]` in `spraypaint/Cargo.toml`.

Nothing is pushed or published unless the owner adds `--execute`.

## Prerequisites

- [`cargo-release`](https://github.com/crate-ci/cargo-release) is installed:
  `cargo install cargo-release --locked`. The configuration was checked with
  version 1.1.7.
- `cargo login` has stored a crates.io token that may publish both crates.
- The release branch is merged, and `main` is checked out, clean and level
  with `origin/main`. `release.toml` refuses any other branch.
- CI is green on that commit, including the semver check.
- `CHANGELOG.md` has every change under `## [Unreleased]`. If the release
  breaks something, its "Migrating from" table is there too. Leave the heading
  as `## [Unreleased]`: the release command renames it.

## The command

Look at the dry run first. It changes nothing:

```sh
cargo release 0.5.0
```

Then do the release:

```sh
cargo release 0.5.0 --execute
```

Give the version in full. `cargo release minor` and the other level names work
too, but a full version is easier to check in the dry run.

## What the command does

In this order, and it asks for confirmation before it starts:

1. Checks that the tree is clean, that the branch is `main` and that it is not
   behind `origin/main`.
2. Sets `version` in both `spraypaint/Cargo.toml` and
   `spraypaint-macros/Cargo.toml`, and rewrites the exact requirement
   `spraypaint-macros = { version = "=X.Y.Z" }` in `spraypaint/Cargo.toml`.
3. In `CHANGELOG.md`, renames `## [Unreleased]` to `## [X.Y.Z] - <today>` and
   puts a new, empty `## [Unreleased]` above it.
4. Makes one commit, `Release X.Y.Z`.
5. Publishes `spraypaint-macros`, waits until crates.io serves it, then
   publishes `spraypaint`. The order comes from the dependency between them.
6. Creates one annotated tag, `vX.Y.Z`, on the release commit.
7. Pushes `main` and the tag to `origin`.

If a step fails, the steps before it are already done. Fix the cause and run
the remaining steps on their own: `cargo release publish --execute`,
`cargo release tag --execute`, `cargo release push --execute`. A published
version cannot be replaced; if a published crate is wrong, yank it and release
the next patch version.

## After the command

1. Create the GitHub release from the tag. Use the new section of
   `CHANGELOG.md` as the notes and the bare version as the title, as the
   earlier releases do:

   ```sh
   gh release create v0.5.0 --title 0.5.0 --notes-file notes.md
   ```

   For a release candidate, add `--prerelease`.
2. Check that <https://docs.rs/spraypaint> built the new version.
3. Close the release ticket for the version and close its milestone.

## Release candidates and 1.0.0

The plan is in [#15](https://github.com/slow-machines/spraypaint/issues/15).

1. Publish one release candidate:

   ```sh
   cargo release 1.0.0-rc.1 --execute
   ```

   The changelog gets a `## [1.0.0-rc.1] - <date>` section. Cargo does not
   select a pre-release unless a user asks for it by name.
2. Wait at least two weeks. Note the date of the release candidate in the 1.0.0
   release ticket.
3. If a breaking fix is needed in that time, merge it and publish
   `1.0.0-rc.2` with the same command. The two weeks start again from that
   date. A fix that breaks nothing does not need a new candidate.
4. After two weeks with no breaking change needed, publish the release:

   ```sh
   cargo release 1.0.0 --execute
   ```

   Before you run it, move the entries from the release-candidate sections
   back under `## [Unreleased]` and delete those headings, so that the 1.0.0
   section lists every change since the last 0.x release.

The semver check in CI compares with the last version on crates.io that is not
a pre-release. Until 1.0.0 is published, that is the last 0.x version.

## Intended breaking changes and the semver check

The semver check fails a pull request whose changes need a larger version bump
than the manifests declare. A pull request that breaks something on purpose
therefore sets the next version by hand: `version` in both manifests and the
`=X.Y.Z` requirement in `spraypaint/Cargo.toml`. At release time, give
`cargo release` that same version and read the dry run before you add
`--execute`.
