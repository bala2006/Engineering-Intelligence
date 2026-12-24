"""Project-local installer. Keep the reviewed checkout for verification and removal."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import py_compile
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory


SOURCE = Path(__file__).resolve().parent
RUNTIME = Path(".engineering-intelligence")
RECEIPT = RUNTIME / "installation.json"
ROOT_FILES = ("ENGINEERING.md", "POLICY.md", "catalog.json", "LICENSE")
ADAPTERS = {
    "codex": "AGENTS.md",
    "opencode": "AGENTS.md",
    "agents": "AGENTS.md",
    "claude": "CLAUDE.md",
    "gemini": "GEMINI.md",
    "cursor": ".cursor/rules/engineering-intelligence.mdc",
    "cline": ".clinerules/engineering-intelligence.md",
    "aider": None,
    "manual": None,
}
HINTS = {
    "codex": (".codex", "AGENTS.override.md"),
    "opencode": (".opencode", "opencode.json", "opencode.jsonc"),
    "claude": (".claude", "CLAUDE.md"),
    "gemini": (".gemini", "GEMINI.md"),
    "cursor": (".cursor",),
    "cline": (".cline", ".clinerules"),
    "aider": (".aider.conf.yml",),
}


def detect(target: Path) -> str:
    """Treat session hints as stronger than repository conventions."""
    hints = set()
    if os.environ.get("CODEX_THREAD_ID"):
        hints.add("codex")
    if os.environ.get("GEMINI_CLI") == "1":
        hints.add("gemini")
    if not hints:
        entries = {p.name for p in target.iterdir()}
        hints = {name for name, markers in HINTS.items() if entries.intersection(markers)}
    return next(iter(hints)) if len(hints) == 1 else "manual"


def kind(path: Path) -> str:
    try:
        info = path.lstat()
    except FileNotFoundError:
        return "missing"
    if stat.S_ISLNK(info.st_mode) or (
        getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT
    ):
        raise ValueError(f"Refusing a link or reparse point at {path}")
    if stat.S_ISDIR(info.st_mode):
        return "directory"
    if stat.S_ISREG(info.st_mode):
        return "file"
    raise ValueError(f"Unexpected file type at {path}")


def checked_path(path: Path) -> str:
    for parent in reversed(path.parents):
        state = kind(parent)
        if state == "missing":
            return "missing"
        if state != "directory":
            raise ValueError(f"Expected a directory at {parent}")
    return kind(path)


def regular(path: Path) -> bytes:
    if kind(path) != "file":
        raise ValueError(f"Expected a regular file at {path}")
    return path.read_bytes()


def walk(directory: Path, *, source: bool = False):
    if kind(directory) != "directory":
        raise ValueError(f"Missing directory {directory}")
    for child in sorted(directory.iterdir()):
        if source and child.name == "__pycache__":
            continue
        yield child
        if kind(child) == "directory":
            yield from walk(child, source=source)


def payload() -> dict[Path, bytes]:
    files = {RUNTIME / name: regular(SOURCE / name) for name in ROOT_FILES}
    for subdir, extensions in (("ei", {".py"}), ("skills", {".md", ".json"})):
        for path in walk(SOURCE / subdir, source=True):
            if path.suffix in extensions and kind(path) == "file":
                files[RUNTIME / path.relative_to(SOURCE)] = regular(path)
    if not files.get(RUNTIME / "ENGINEERING.md") or not files.get(RUNTIME / "POLICY.md"):
        raise ValueError("Empty entrypoint or policy")
    return files


def adapter(harness: str) -> dict[Path, bytes]:
    name = ADAPTERS[harness]
    if not name:
        return {}
    folder = SOURCE / "adapters"
    if kind(folder) != "directory":
        raise ValueError("Missing adapters")
    body = regular(folder / "project.md")
    if harness == "cursor":
        body = regular(folder / "cursor.mdc").rstrip() + b"\n\n" + body
    return {Path(name): body}


def select(target: Path, requested: str) -> str:
    harness = detect(target) if requested == "auto" else requested
    # AGENTS.md and CLAUDE.md can shadow one another in other tools.
    conflicts = {
        "AGENTS.md": ("AGENTS.override.md", "CLAUDE.md"),
        "CLAUDE.md": ("AGENTS.md", ".claude/CLAUDE.md"),
    }
    path = ADAPTERS[harness]
    if path:
        for other in (path, *conflicts.get(path, ())):
            for parent in reversed(Path(other).parents):
                if kind(target / parent) == "file":
                    print(f"Keeping {parent} intact. Using manual activation.")
                    return "manual"
            if checked_path(target / other) != "missing":
                print(f"Keeping {other} intact. Using manual activation.")
                return "manual"
    return harness


def receipt(harness: str, created: int) -> bytes:
    return (json.dumps({"format": 1, "harness": harness, "created_dirs": created}) + "\n").encode()


def parents(files: dict[Path, bytes]) -> list[Path]:
    paths = {p for path in files for p in path.parents if p != Path(".")}
    return sorted(paths, key=lambda path: (len(path.parts), path))


def add_verified_cache(target: Path, files: dict[Path, bytes], directories: list[Path]) -> None:
    """Accept bytecode only if rebuilt identically from an already verified source."""
    cache = RUNTIME / "ei" / "__pycache__"
    if kind(target / cache) == "missing":
        return
    if kind(target / cache) != "directory":
        raise ValueError(f"Unexpected file at {cache}")
    expected = {
        f"{p.stem}.{sys.implementation.cache_tag}.pyc": p
        for p in files if p.parent == cache.parent and p.suffix == ".py"
    }
    directories.append(cache)
    with TemporaryDirectory() as temp:
        for item in (target / cache).iterdir():
            if item.name not in expected or kind(item) != "file":
                raise ValueError(f"Unknown cache entry {item}. Preserve it before retrying.")
            generated = Path(temp) / item.name
            py_compile.compile(str(target / expected[item.name]), cfile=str(generated),
                               doraise=True, optimize=0,
                               invalidation_mode=py_compile.PycInvalidationMode.TIMESTAMP)
            if regular(item) != generated.read_bytes():
                raise ValueError(f"Unverified cache {item}. Preserve it before retrying.")
            files[cache / item.name] = generated.read_bytes()


def inspect_install(target: Path) -> tuple[str, dict[Path, bytes], list[Path]]:
    """Reconstruct every allowed path from trusted source, never a manifest path."""
    if kind(target / RUNTIME) != "directory":
        raise ValueError(f"Expected an installed runtime at {target / RUNTIME}")
    raw = regular(target / RECEIPT)
    spec = json.loads(raw)
    if not isinstance(spec, dict):
        raise ValueError("Invalid installation record")
    harness, count = spec.get("harness"), spec.get("created_dirs")
    if not isinstance(harness, str) or harness not in ADAPTERS:
        raise ValueError("Unknown installed adapter")
    pointers = adapter(harness)
    folders = parents(pointers)
    if type(count) is not int or not 0 <= count <= len(folders) or raw != receipt(harness, count):
        raise ValueError("Invalid installation record")
    files = payload()
    files[RECEIPT] = raw
    directories = parents(files)
    for folder in directories:
        if kind(target / folder) != "directory":
            raise ValueError(f"Missing directory {folder}")
    for path, data in files.items():
        if regular(target / path) != data:
            raise ValueError(f"Changed {path}. Preserve edits and use the original checkout.")
    add_verified_cache(target, files, directories)
    expected = set(files).union(directories)
    for entry in walk(target / RUNTIME):
        if entry.relative_to(target) not in expected:
            raise ValueError(f"Unexpected installed path {entry}. Preserve it before retrying.")
    for path, data in pointers.items():
        if checked_path(target / path) != "file" or regular(target / path) != data:
            raise ValueError(f"Changed {path}. Preserve edits and use the original checkout.")
    files.update(pointers)
    if count:
        directories.extend(folders[-count:])
    return harness, files, directories


def smoke(target: Path) -> None:
    for command in ("validate", "route", "load"):
        args = [sys.executable, "-I", "-B", str(target / RUNTIME / "ei"), command]
        if command == "route":
            args.append("--json")
        if command != "validate":
            args.append("debug a regression")
        result = subprocess.run(args, cwd=target, capture_output=True, timeout=45)
        if result.returncode:
            reason = (result.stderr + result.stdout).decode(errors="replace")[-2000:]
            raise ValueError(f"{command} failed ({result.returncode})\n{reason}")
        if command == "route" and "debugging-root-cause" not in json.loads(result.stdout)["skills"]:
            raise ValueError("route did not select debugging-root-cause")
        if command == "load":
            policy = (target / RUNTIME / "POLICY.md").read_text(encoding="utf-8").strip()
            if not result.stdout.startswith(policy.encode()) or (
                b"skills/debugging-root-cause/SKILL.md" not in result.stdout
            ):
                raise ValueError("load did not include the policy and debugging-root-cause")


def activation(harness: str) -> None:
    print(f"Harness: {harness}")
    if harness == "aider":
        print("Start from the project root: aider --read .engineering-intelligence/ENGINEERING.md")
    elif harness == "manual":
        print("Manual activation. Read ENGINEERING.md and POLICY.md inside .engineering-intelligence/.")
    else:
        print(f"Project instructions: {ADAPTERS[harness]}. Check discovery in a new session.")


def install(target: Path, requested: str, dry_run: bool) -> None:
    if kind(target / RUNTIME) != "missing":
        harness, _, _ = inspect_install(target)
        if requested not in {"auto", harness} and not (
            harness == "manual" and select(target, requested) == "manual"
        ):
            raise ValueError(f"Already installed for {harness}. Uninstall first to change adapters.")
        activation(harness)
        if not dry_run:
            smoke(target)
            print("Existing installation verified. No changes.")
        else:
            print("Files already match. No changes or execution.")
        return
    harness = select(target, requested)
    pointers = adapter(harness)
    new_dirs = [p for p in parents(pointers) if kind(target / p) == "missing"]
    files = payload()
    files[RECEIPT] = receipt(harness, len(new_dirs))
    directories = parents(files) + new_dirs
    files.update(pointers)
    activation(harness)
    if dry_run:
        print(f"Would create {len(files)} files in {target}. No changes or execution.")
        return

    created_dirs, created_files = [], []
    try:
        for path in directories:
            (target / path).mkdir()
            created_dirs.append(path)
        for path, data in files.items():
            with (target / path).open("xb") as stream:
                created_files.append(path)
                stream.write(data)
        inspect_install(target)
        smoke(target)
    except BaseException:
        # Never delete a pre-existing path, even if another installer won the race.
        for path in reversed(created_files):
            if checked_path(target / path) == "file" and regular(target / path) == files[path]:
                (target / path).unlink()
        for path in reversed(created_dirs):
            if checked_path(target / path) == "directory" and not any((target / path).iterdir()):
                (target / path).rmdir()
        raise
    print(f"Installed and verified {len(files)} files in {target}.")


def uninstall(target: Path, dry_run: bool) -> None:
    harness, files, directories = inspect_install(target)
    if dry_run:
        print(f"Would remove {len(files)} managed files for {harness} from {target}.")
        return
    removed = []
    try:
        for path in reversed(files):
            if checked_path(target / path) != "file" or regular(target / path) != files[path]:
                raise ValueError(f"Concurrent change at {path}. Stopping removal.")
            (target / path).unlink()
            removed.append(path)
    except BaseException:
        for path in reversed(removed):
            if checked_path(target / path) == "missing":
                with (target / path).open("xb") as stream:
                    stream.write(files[path])
        raise
    for path in reversed(directories):
        if checked_path(target / path) == "directory" and not any((target / path).iterdir()):
            (target / path).rmdir()
    print(f"Removed {len(files)} managed files from {target}.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    for action in ("install", "verify", "uninstall"):
        sub = commands.add_parser(action)
        sub.add_argument("--target", type=Path, required=True, help="Existing project root")
        if action == "install":
            sub.add_argument("--harness", choices=["auto", *ADAPTERS], default="auto")
        if action != "verify":
            sub.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    try:
        target = Path(os.path.abspath(args.target))
        if checked_path(target) != "directory":
            raise ValueError("Target must be an existing project directory")
        if target == SOURCE or target.is_relative_to(SOURCE / "skills") or target.is_relative_to(SOURCE / "ei"):
            raise ValueError("Choose a separate project, outside the framework runtime.")
        if args.action == "install":
            install(target, args.harness, args.dry_run)
        elif args.action == "verify":
            harness, _, _ = inspect_install(target)
            smoke(target)
            activation(harness)
            print("Verified local files, validation, route and load.")
        else:
            uninstall(target, args.dry_run)
        return 0
    except (OSError, ValueError, py_compile.PyCompileError, subprocess.TimeoutExpired) as error:
        print(f"Setup failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
