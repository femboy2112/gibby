# Releasing Gibby — coordinator quickstart

Read [release contract](RELEASE_CONTRACT.md) and [names](RELEASE_NAMES.md). No user tag juggling.

1. Inspect main, tags, releases, worktree, lock, upstream pin, accepted scope and unresolved blockers. Integrate feature work first; choose patch for a compatible checkpoint, minor for coherent major capability/break; explicit alpha/RC version if needed. Create release/vX.Y.Z from fresh main.
2. Write a notes file outside the worktree, e.g.:

```markdown
### Changes
- Describe the actual scope.
### Evidence
- Exact integration SHA, commands/results and applicable receipts; what was not tested.
### Limitations
- Advertised profile, unimplemented gates, dependency/license holds, migration caveats.
### Installation and rollback
- Actual runtime dependencies and tested install/rollback steps (or disclose unqualified).
```

3. Run (Python 3.11+ is **development/CI only**; product remains Rust):

```sh
python3 scripts/release/release.py next patch
python3 scripts/release/release.py prepare --bump patch --notes /tmp/gibby-notes.md
# or --bump minor, or --version 0.2.0-rc.1 (strictly advancing SemVer)
python3 scripts/release/release.py inspect
python3 -m unittest discover -s scripts/release -p 'test_*.py'
git add Cargo.toml Cargo.lock CHANGELOG.md
git commit -m 'release: prepare next qualified candidate'
```

Preparation checks clean tree, target ordering and notes; uses Rust 1.85.0 cargo metadata to update/create lock and verifies locked metadata. Restore the three candidate files on failure. Review dependency changes; no silent lock churn or unreviewed upgrades. Inspect reports candidate/publication status, not an actual build. Run scoped release probes and record receipts; merge via normal integration, then automatic release workflow on main. If a release fails, fix and rerun the same untagged candidate or advance version if already published.

4. [Release workflow](../.github/workflows/release.yml): no release on sentinel; candidate checks and build/tests on exact main commit; publisher only on authorized 0.x version, audited license + notices and current main. It tags, uploads a draft and publishes a GitHub prerelease. Dispatch from main to retry; existing public release skipped. Check tag SHA, release, assets and checksum. Do not call a version published from CI test success alone.

5. License hold: leave release/policy.toml false until explicit owner decision and compatible distribution audit. Build candidates but do not publish binary packages or tags. The owner need not approve every ordinary subsequent 0.x release. Stable 1.0 requires separate acceptance.

Initial suggested checkpoint is 0.0.1, "Please Stand By", after lock and bootstrap release gates. No claim of pixel-sovereignty milestone completion. The initial tooling setup does not cut or publish a version.

Recovery: if a matching tag exists at current main and public release is absent/draft, dispatch again; exact tag/receipt and draft assets are checked before completion. If the tag belongs to a different SHA, never move it; inspect and reconcile interrupted publication separately. No force push, registry publish or mutation of published archives. Record unresolved gates, then continue safe independent work.
