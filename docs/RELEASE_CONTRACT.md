# Gibby release and version contract

Owner delegation, 2026-12-04: autonomously prepare, qualify, tag and publish eligible development releases as work progresses. No individual owner approval for routine qualifying 0.x releases. This supersedes earlier blanket requirements for owner approval of every version/tag. It does **not** authorize changing the license, claiming 1.0 early, changing default terminals, publishing private material, or waiving safety/quality gates. The [1.0 product contract](GIBBY_1_0_SPEC.md) remains normative.

## 1. One version, one identity

Cargo.toml [package].version is canonical for the executable, SDK distributed with it, changelog, package name and Git tag. The version printed by the executable is derived from Cargo; don't hardcode it in tests. A source version is a candidate, not proof of publication. An exact Git SHA is implementation identity. GAP wire protocol versions and configuration/schema revisions are independent negotiated contracts, not aliases for the package version. Record compatibility and migration separately.

| Increment | Meaning |
|---|---|
| 0.0.0 | Unreleased bootstrap sentinel; never tag or publish |
| 0.0.x | Useful engineering checkpoints before the pixel-sovereignty milestone |
| 0.y.z -> 0.y.(z+1) | Compatible fixes, small additive changes, docs or tests worth a release; don't bump for each commit |
| 0.y.z -> 0.(y+1).0 | Substantial coherent capability/milestone or compatibility break (API, protocol, config, MSRV, supported behavior); document the evidence and migration |
| 0.y.z-alpha.N | Scoped experimental checkpoints; increment N for a new candidate |
| 0.y.z-rc.N | Candidate for that exact numeric release; qualify the stated scope and increment N on changes |
| 1.0.0 | All normative 1.0 gates, exact-candidate and operator acceptance, explicit owner promotion |
| >=1.0.0 | Conventional SemVer: patch compatible fixes, minor compatible features, major incompatible changes; stable automation enabled only after separate 1.0 policy ratification |

The roadmap's milestone numbers are planning labels, not mandatory version jumps; choose the smallest truthful increment and update milestone mappings if needed. Never use a minor release number as evidence that its roadmap gate passed. No build-metadata/development suffixes in release tags. Never use an already-published version for different source or artifacts, skip versions to disguise missing gates, or force-update a tag. Stable 1.0 RCs need the explicit scope/acceptance policy; this initial automatic publisher is restricted to major 0.

## 2. The Broadcast Standard

Gibby is a television that happens to be a terminal. Releases are episodes of an increasingly implausible public-service broadcast. A version becomes **S<major> CH<minor, minimum two digits> / Take <patch>: <channel slogan>**. Alpha/RC numbers add a test-broadcast suffix to the title; they do not change the numeric slots. See [RELEASE_NAMES.md](RELEASE_NAMES.md). The name is deterministic and cosmetic: only plain SemVer in Cargo, tags and filenames. The annotated tag first line and GitHub title match.

## 3. Autonomous coordinator

One release coordinator (human or agent) per integration wave. Feature branches don't bump versions. Integrate independently gated features, then prepare a short dedicated release branch from fresh main. Use scripts/release/release.py to calculate the next version, prepend a versioned changelog, resolve and commit Cargo.lock using the qualified Rust floor, and validate the package/notes/lock together. Commit the preparation; no feature code in the release-only commit. Avoid parallel bumps. Run applicable milestone-specific probes, record exact scope, evidence/receipts, limitations and migration/rollback; a passing bootstrap smoke does not certify a milestone.

Autonomous routine release authority covers safe pre-1.0 checkpoints, additive features and fixes within the existing product/security envelope. Changes that newly activate privileged/system actions, data collection/export, permission boundaries or an incompatible risk-bearing security policy require owner approval before promotion. No P0/P1 blocker (security breach, data loss, broken recovery, repeatable crash/corruption in advertised scope, unbounded resource use) may be waived. Missing physical hardware or an unrun gate must be stated; do not promote the unsupported capability. A limited engineering prerelease may omit unimplemented capabilities, explicitly and honestly.

After integration, merge the release prep to main with its normal review/gates. No manual tag required: the [automatic release workflow](../.github/workflows/release.yml) checks every main push (and can retry on dispatch), skips the bootstrap sentinel and previously tagged versions, builds/tests the exact candidate, and publishes only if all publication gates pass. If a newer main head supersedes a candidate before publishing, skip it and qualify the new head instead. No force pushes or tag rewrites. Do not trigger publication from PR/fork code.

## 4. Mechanically enforced baseline

The release workflow uses Ubuntu 24.04 x86_64; Rust 1.85.0 and current stable (record resolved versions). Require a committed matching Cargo.lock, matching version/changelog/notes, Rust formatting, locked headless/desktop tests, check/clippy, release build, executable version/probe and actual PTY smoke on release binary under Xvfb. Keep source clean; package exact candidate. Run tooling tests even on sentinel. These are **minimum** gates; coordinator must also execute every applicable product/upgrade/security probe for the released scope, include honest evidence and limitations in notes. Offscreen/CI is not physical X11/Wayland/owner acceptance. Update CI gates when replacing the bootstrap desktop adapter; never silently remove its behavioral equivalents.

## 5. Release states and artifacts

- **Integrated:** code on main; not a release.
- **Candidate:** versioned source/lock/notes and qualification in progress; tests may fail.
- **Qualified:** exact candidate passed required gates; distribution can still be blocked.
- **Published engineering prerelease:** immutable annotated vX.Y.Z[-alpha.N|-rc.N] tag plus GitHub prerelease with archive, checksum and receipt. Every 0.x release is explicitly pre-1.0/engineering, not production-ready. Do not mark it latest stable.
- **Stable:** only after owner-approved 1.0 policy and all product gates.

Artifacts: Linux x86_64 tar.gz containing executable, README, versioned notes, brand icon, license and third-party notices, and qualification receipt (exact SHA/version, toolchains, target, exact dependency pin, passed automated gates and their scope); SHA256SUMS alongside. No package registries, automatic installation or system-default changes. Release notes document target, known limitations, actual runtime dependencies, installation and rollback. No public CI artifact containing a redistributable binary until distribution is authorized.

## 6. Publication hold and restart

The existing license decision is pending. release/policy.toml starts with distribution_approved=false. This is a deliberate hard hold, not a failed build. To unlock after the owner chooses a license and the dependency/distribution audit is accepted, add LICENSE and THIRD-PARTY-NOTICES.md, record the owner decision and set distribution_approved=true in a reviewed commit. The initial workflow only publishes major-0 releases, and only from trusted main. Do not flip the hold autonomously or replace it with an invented license. Candidates can be built/tested before that decision; do not tag or distribute them as accepted public releases.

Publisher verifies current main, exact artifact checksums/receipt and immutable tag identity; tags are annotated and never overwritten. Publication uses a draft then makes it visible as a prerelease. If a job fails after tag creation, retry on the same main candidate; a matching unfinished draft may be completed, but an existing public release is never overwritten. If the main head moved, inspect the interrupted tag/draft and recover explicitly rather than silently repointing it. A later release corrects a published mistake. Concurrency serializes release workflows; published tags are skipped. Record the release URL, exact SHA and CI receipt in the handoff; do not misreport skipped or unrun work.

## 7. Operator burden

Agents do the version choice, preparation, lock generation, tests, notes, artifact checks and release verification. Ask the operator only for true policy decisions (license, new authority, stable promotion) or physical/subjective acceptance that cannot be automated. Continue safe development while a publication hold remains. No invented release evidence, no repetitive owner permission request for ordinary qualified 0.x increments.
