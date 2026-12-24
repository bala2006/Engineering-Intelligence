"""Compile a strict, YAML-compatible subset to a deterministic routing index."""

import hashlib
import json
import re
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ID = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
FIELDS = ("domain", "triggers", "requires", "version", "reviewed")


def read(root, rel):
    path = root / rel
    if not path.resolve().is_relative_to(root.resolve()):
        raise ValueError(f"outside framework: {rel}")
    return path.read_text(encoding="utf-8")


def digest(value):
    return hashlib.sha256(value.encode("utf-8")).hexdigest()


def unpack(source):
    front, sep, body = source.partition("\n---\n")
    lines = front.splitlines()
    if not sep or len(lines) != 4 + len(FIELDS) or lines[0] != "---" or lines[3] != "metadata:":
        raise ValueError("expected EI frontmatter and Markdown body")
    name = lines[1].removeprefix("name: ")
    if not lines[1].startswith("name: ") or len(name) > 64 or not ID.fullmatch(name):
        raise ValueError("invalid name")
    record = {}
    for key, line in zip(("description", *FIELDS), (lines[2], *lines[4:])):
        prefix = ("  " if key in FIELDS else "") + key + ": "
        if not line.startswith(prefix):
            raise ValueError(f"expected {prefix!r}")
        value = json.loads(line[len(prefix):])
        if not isinstance(value, str) or value != value.strip() or (not value and key != "requires"):
            raise ValueError(f"invalid {key}")
        if any(ord(c) < 32 for c in value):
            raise ValueError(f"control character in {key}")
        record[key] = value
    if len(record["description"]) > 1024 or not name.startswith(record["domain"] + "-"):
        raise ValueError("description too long or domain prefix mismatch")
    if not re.fullmatch(r"[a-z]+", record["domain"]):
        raise ValueError("invalid domain")
    if not re.fullmatch(r"\d+\.\d+\.\d+", record["version"]):
        raise ValueError("expected major.minor.patch")
    if date.fromisoformat(record["reviewed"]).isoformat() != record["reviewed"]:
        raise ValueError("expected YYYY-MM-DD")
    for key in ("triggers", "requires"):
        values = record[key].split("|") if record[key] else []
        if any(not v or v != v.strip() for v in values) or len(set(map(str.casefold, values))) != len(values):
            raise ValueError(f"empty, duplicate or untrimmed {key}")
        record[key] = values
    if "(references/guide.md)" not in body or not body.strip().startswith("# "):
        raise ValueError("missing heading or guide link")
    return name, record, body.strip()


def closure(skills, roots):
    """Stable postorder with an explicit path for cycle diagnostics."""
    done, stack, result = set(), [], []

    def visit(name):
        if name in done:
            return
        if name in stack:
            raise ValueError("cycle: " + " -> ".join([*stack, name]))
        if name not in skills:
            raise ValueError(f"unknown skill: {name}")
        stack.append(name)
        for dep in skills[name]["requires"]:
            visit(dep)
        stack.pop()
        done.add(name)
        result.append(name)

    for name in roots:
        visit(name)
    return result


def build(root=ROOT):
    domains, skills = {}, {}
    for folder in sorted((root / "skills").iterdir()):
        if not folder.is_dir():
            continue
        try:
            source = read(root, folder / "SKILL.md")
            name, data, body = unpack(source)
            guide = read(root, folder / "references/guide.md")
            if name != folder.name or not guide.strip().startswith("# "):
                raise ValueError("directory mismatch or invalid guide heading")
            data["body"] = {"sha256": digest(body), "bytes": len(body.encode())}
            data["guide"] = {"sha256": digest(guide.strip()), "bytes": len(guide.strip().encode())}
            skills[name] = data
            domains.setdefault(data["domain"], []).append(name)
        except (ValueError, OSError) as exc:
            raise ValueError(f"{folder.name}: {exc}") from exc
    if not skills:
        raise ValueError("no skills found")
    closure(skills, skills)
    return {"format": 1, "policy": digest(read(root, "POLICY.md")), "domains": domains, "skills": skills}


def catalog(root=ROOT):
    data = json.loads(read(root, "catalog.json"))
    if not isinstance(data, dict) or data.get("format") != 1 or not isinstance(data.get("skills"), dict):
        raise ValueError("invalid catalog format")
    for name in data["skills"]:
        if not ID.fullmatch(name):
            raise ValueError("unsafe skill name")
    return data


def write_index(root=ROOT):
    value = json.dumps(build(root), indent=2, ensure_ascii=False) + "\n"
    path = root / "catalog.json"
    if path.is_symlink():
        raise ValueError("refusing symlinked index")
    from tempfile import NamedTemporaryFile
    with NamedTemporaryFile("w", encoding="utf-8", newline="\n", dir=root, delete=False) as stream:
        stream.write(value)
    Path(stream.name).replace(path)


def validate(root=ROOT):
    actual = build(root)
    if catalog(root) != actual:
        raise ValueError("catalog drift: review sources, then regenerate with 'index'")
    if "POLICY.md" not in read(root, "ENGINEERING.md"):
        raise ValueError("entrypoint must reference POLICY.md")
    return actual
