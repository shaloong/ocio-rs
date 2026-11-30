# Releasing ocio-rs

Publish `ocio-sys` and `ocio-rs` at the same version, from the same validated
commit on `main`.

## Prepare a candidate

1. Compare `origin/main...origin/develop`. If `develop` is behind, merge the
   missing `main` history into `develop` before preparing the release.
2. Update both manifests, the wrapper's dependency on `ocio-sys`, the workspace
   lockfile and the standalone validation tools' lockfiles. Record user-visible
   changes in the changelog, document migration steps in both languages, and
   check build instructions and support information against the candidate.
3. Target `develop` with the preparation PR. Preserve contributor commits when
   merging. Open the release promotion PR from **develop to main**.

## Candidate validation

Dispatch `CI`, `Release Audit` and `Sanitizers` on the candidate ref and
record the commit and completed runs in the promotion PR. The
[coverage matrix](../STATUS.md#continuous-integration) lists the platforms and
native versions exercised by each workflow.

To reproduce the release audit locally, use a clean recursive checkout, stable
Cargo with workspace packaging support, a C++17 compiler, CMake 3.17+ and
PowerShell 7.4+. Clear backend, source and linker overrides first.

```powershell
cargo fetch --locked
pwsh -NoProfile -File tools/release_audit.ps1 -IncludeBundled -IncludeTopLevelPackage -Offline
```

The audit runs lint, tests, rustdoc and parity checks; packages both crates;
builds the extracted `ocio-sys` with default fallback and with `bundled,v2_6`;
and tests native behavior at the baseline and 2.6 interface levels.
`-Offline` uses Cargo's populated cache for package and extracted-source
verification. Inspect the archives for native sources, build helpers, license
and matching dependency metadata.

Cargo stages the local `ocio-sys` package to verify `ocio-rs` before either
is published. If a registry mirror prevents Cargo from finding the staged
sibling, use a clean Cargo home without source replacement, populate its cache,
and repeat the audit.

## Promote and synchronize

Merge the passing promotion PR with a merge commit. Then open a **main to
develop** PR and merge it without squashing or rebasing. This carries the new
release commit back to `develop` even if the file trees are identical. If
there are conflicts, resolve them on a temporary branch based on `develop`
that merges `main`.

```sh
git fetch origin
git merge-base --is-ancestor origin/main origin/develop
git rev-list --left-right --count origin/main...origin/develop
```

The ancestry check must succeed and the left-hand count must be zero.
Delete merged temporary branches. Keep `main` as the default branch.

## Publish

1. From the validated `main` commit, run `cargo publish -p ocio-sys --registry crates-io`.
2. Wait for that version to appear in the crates.io index. Run
   `cargo publish -p ocio-rs --registry crates-io --dry-run`, then repeat
   without `--dry-run`.
3. Check both versions on crates.io and docs.rs. In a separate registry-only
   consumer, run a non-identity CPU transform with the default backend, both
   with and without a compatible system installation. Also verify explicit
   `system` with `OCIO_RS_LINK=dynamic`.
4. Tag the same `main` commit and publish the GitHub release. Use the headings
   **Highlights** and **Breaking changes**, link the migration notes, and
   close any release-request issue after both crates are available.
