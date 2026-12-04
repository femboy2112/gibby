#!/usr/bin/env python3
"""Gibby development-only release tooling. No network publication."""
import argparse
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PATTERN = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-(alpha|rc)\.([1-9][0-9]*))?\Z")
SLOGANS = (
    "Please Stand By", "No Signal Required", "This Is Not a Screenshot",
    "We Interrupt This Terminal", "As Seen on TTY", "Normal Service Has Not Resumed",
    "This Feature Is Intentional", "The Pixels Have Been Informed", "Some Assembly Required",
    "Technically Functional", "Nothing Is on Fire", "Do Not Adjust Your Set",
    "The Problem Is Not at Your End", "Unscheduled Programming", "No Commercial Interruptions",
    "The Terminal Has Left the Terminal", "Rated G for Gibson",
    "Please Remain Approximately Calm", "Everything Is Under Consideration",
    "Broadcast Standards Were Consulted",
)
HEADINGS = ("Changes", "Evidence", "Limitations", "Installation and rollback")


def parts(version):
    match = PATTERN.fullmatch(version)
    if not match:
        raise ValueError("expected X.Y.Z, X.Y.Z-alpha.N or X.Y.Z-rc.N; no leading zeros")
    a, b, c, phase, n = match.groups()
    return int(a), int(b), int(c), phase, int(n or 0)


def order(version):
    a, b, c, phase, n = parts(version)
    return a, b, c, {"alpha": 0, "rc": 1, None: 2}[phase], n


def title(version):
    a, b, c, phase, n = parts(version)
    slogan = "This Is Not a Test" if a and b == 0 else (
        SLOGANS[b] if b < len(SLOGANS) else "Scheduled Technical Difficulties"
    )
    result = f"Gibby v{version} — S{a} CH{b:02d} / Take {c}: {slogan}"
    return result + (f" (Test Broadcast {phase}.{n})" if phase else "")


def next_version(current, bump):
    a, b, c, phase, _ = parts(current)
    if phase:
        raise ValueError("prerelease: use --version to advance or promote explicitly")
    if bump == "patch":
        return f"{a}.{b}.{c+1}"
    if bump == "minor":
        return f"{a}.{b+1}.0"
    raise ValueError("unknown bump")


def read_toml(path):
    with path.open("rb") as stream:
        return tomllib.load(stream)


def version_at(root):
    return read_toml(root / "Cargo.toml")["package"]["version"]


def validate_notes(notes):
    if re.search(r"^#{1,2} ", notes, re.M):
        raise ValueError("notes may not contain H1/H2 headings")
    found = re.findall(r"^### (.+)$", notes, re.M)
    if found != list(HEADINGS):
        raise ValueError("notes must contain exact ordered H3 sections: " + ", ".join(HEADINGS))
    for section in re.split(r"^### .+\n", notes, flags=re.M)[1:]:
        if not section.strip():
            raise ValueError("empty release notes section")
    return notes.strip()


def entry(version, notes):
    return f"## [{version}] — {title(version)}\n\n{validate_notes(notes)}\n"


def get_notes(root, version):
    changelog = (root / "CHANGELOG.md").read_text()
    heading = f"## [{version}] — {title(version)}"
    if changelog.splitlines().count(heading) != 1:
        raise ValueError("missing or duplicate exact version/title in CHANGELOG.md")
    if len(re.findall(r"^## \[" + re.escape(version) + r"\](?: |$)", changelog, re.M)) != 1:
        raise ValueError("duplicate version in CHANGELOG.md")
    body = changelog.split(heading + "\n", 1)[1]
    return validate_notes(re.split(r"^## ", body, maxsplit=1, flags=re.M)[0].strip())


def validate_lock(root, version):
    lock = root / "Cargo.lock"
    if not lock.is_file():
        raise ValueError("Cargo.lock missing; commit qualified lock before candidate")
    matches = [p for p in read_toml(lock)["package"] if p["name"] == "gibby" and "source" not in p]
    if len(matches) != 1 or matches[0]["version"] != version:
        raise ValueError("Cargo.lock root package does not match Cargo.toml")


def inspect(root):
    version = version_at(root)
    a, _, _, phase, _ = parts(version)
    candidate = version != "0.0.0"
    if version.startswith("0.0.0-"):
        raise ValueError("0.0.0 is a reserved bootstrap sentinel")
    if candidate:
        validate_lock(root, version)
        get_notes(root, version)
    policy = read_toml(root / "release/policy.toml")
    approved = policy.get("distribution_approved") is True
    if approved:
        decision = policy.get("owner_license_decision", "")
        if not isinstance(decision, str) or not decision.strip():
            raise ValueError("distribution approval needs recorded owner license decision")
        for path in ("LICENSE", "THIRD-PARTY-NOTICES.md"):
            if not (root / path).is_file() or not (root / path).read_text().strip():
                raise ValueError("distribution approval requires " + path)
    eligible = candidate and a == 0 and approved
    return {
        "version": version, "tag": "v" + version, "title": title(version),
        "candidate": str(candidate).lower(), "eligible": str(eligible).lower(),
        "hold": "none" if eligible else (
            "bootstrap sentinel" if not candidate else
            "stable line requires separate policy" if a else "license/distribution hold"
        ),
    }


def git(root, *args):
    return subprocess.check_output(["git", *args], cwd=root, text=True).strip()


def set_manifest_version(manifest, target):
    # Only replace the package's version, never a dependency's version.
    section = re.search(r"(?ms)^\[package\]\s*\n(.*?)(?=^\[|\Z)", manifest)
    if not section:
        raise ValueError("missing [package] section")
    old = section.group(1)
    new, count = re.subn(r'(?m)^version\s*=\s*"[^"]+"\s*$', f'version = "{target}"\n', old)
    if count != 1:
        raise ValueError("expected exactly one package version assignment")
    return manifest[:section.start(1)] + new + manifest[section.end(1):]


def prepare(root, target, notes):
    old_version = version_at(root)
    parts(target)
    if parts(target)[0] != 0 or target.startswith("0.0.0"):
        raise ValueError("automatic preparation is major-0 only, excluding sentinel")
    if order(target) <= order(old_version):
        raise ValueError("target must advance the current source version")
    if git(root, "status", "--porcelain"):
        raise ValueError("prepare requires a clean worktree; notes outside repository")
    for tag in git(root, "tag", "--list", "v*").splitlines():
        try:
            tag_order = order(tag[1:])
        except ValueError:
            continue
        if order(target) <= tag_order:
            raise ValueError("target must advance all existing release tags")
    notes = validate_notes(notes)
    paths = [root / p for p in ("Cargo.toml", "Cargo.lock", "CHANGELOG.md")]
    original = {p: p.read_bytes() if p.exists() else None for p in paths}
    try:
        manifest, lock, changelog = paths
        text = changelog.read_text()
        if re.search(r"^## \[" + re.escape(target) + r"\]", text, re.M):
            raise ValueError("target already appears in changelog")
        manifest.write_text(set_manifest_version(manifest.read_text(), target))
        if version_at(root) != target:
            raise ValueError("manifest update failed")
        anchor = re.search(r"^## \[", text, re.M)
        position = anchor.start() if anchor else len(text)
        changelog.write_text(text[:position].rstrip() + "\n\n" + entry(target, notes) + "\n" + text[position:])
        # Metadata updates the workspace root version in the existing resolution.
        # On bootstrap it also creates the initial lock; review dependency diff.
        subprocess.run(["cargo", "+1.85.0", "metadata", "--format-version", "1"],
                       cwd=root, stdout=subprocess.DEVNULL, check=True)
        subprocess.run(["cargo", "+1.85.0", "metadata", "--locked", "--format-version", "1"],
                       cwd=root, stdout=subprocess.DEVNULL, check=True)
        inspect(root)
    except BaseException:
        for path, data in original.items():
            if data is None:
                path.unlink(missing_ok=True)
            else:
                path.write_bytes(data)
        raise
    print(title(target))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("inspect")
    sub.add_parser("notes")
    name = sub.add_parser("name")
    name.add_argument("version")
    nxt = sub.add_parser("next")
    nxt.add_argument("bump", choices=("patch", "minor"))
    prep = sub.add_parser("prepare")
    choice = prep.add_mutually_exclusive_group(required=True)
    choice.add_argument("--bump", choices=("patch", "minor"))
    choice.add_argument("--version")
    prep.add_argument("--notes", required=True, type=Path)
    args = parser.parse_args()
    try:
        if args.command == "inspect":
            for key, value in inspect(ROOT).items():
                print(f"{key}={value}")
        elif args.command == "notes":
            print(get_notes(ROOT, version_at(ROOT)))
        elif args.command == "name":
            print(title(args.version))
        elif args.command == "next":
            print(next_version(version_at(ROOT), args.bump))
        else:
            target = args.version or next_version(version_at(ROOT), args.bump)
            prepare(ROOT, target, args.notes.read_text())
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"release: {error}\n")


if __name__ == "__main__":
    main()
