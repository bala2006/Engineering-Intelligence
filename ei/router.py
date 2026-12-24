"""Select a bounded, dependency-complete set. Never execute skill content."""

import re

from .catalog import ROOT, closure, digest, read, unpack


def words(text):
    return tuple(re.findall(r"[\w]+(?:\+\+|#)?", text.casefold().replace("_", " ")))


def rank(data, task, domain=None):
    tokens = words(task)
    hits = []
    if domain and domain not in data["domains"]:
        raise ValueError(f"unknown domain: {domain}")
    for group, names in data["domains"].items():
        if domain and group != domain:
            continue
        for name in names:
            triggers = data["skills"][name]["triggers"]
            matched = {}
            for phrase in [name, *triggers]:
                key = words(phrase)
                if key and key not in matched and any(
                    tokens[i:i+len(key)] == key for i, token in enumerate(tokens) if token == key[0]
                ):
                    matched[key] = phrase
            # Nested synonyms should not outweigh independent evidence.
            unique = [key for key in matched if not any(
                len(other) > len(key) and any(other[i:i+len(key)] == key for i in range(len(other)))
                for other in matched)]
            if unique:
                score = sum(1 + 2 * (len(key) - 1) for key in unique)
                hits.append({"id": name, "score": score, "matches": [matched[k] for k in unique]})
    return sorted(hits, key=lambda item: (-item["score"], item["id"]))


def heading(name, kind):
    return f"\n\n<!-- skills/{name}/{'SKILL.md' if kind == 'body' else 'references/guide.md'} -->\n"


def select(data, task="", *, include=(), deep=(), active=(), domain=None, limit=3,
           budget=8500, root=ROOT):
    skills = data["skills"]
    if limit < 1 or budget < 1:
        raise ValueError("limit and budget must be positive")
    explicit = list(dict.fromkeys([*include, *deep]))
    closure(skills, [*explicit, *active])
    policy = read(root, "POLICY.md")
    if digest(policy) != data["policy"]:
        raise ValueError("policy drift: run validate")
    used = len(policy.strip().encode()) + 1
    if used > budget:
        raise ValueError(f"policy alone needs {used} bytes")
    hits = rank(data, task, domain)
    fallback = not hits and not explicit
    if fallback and domain:
        raise ValueError("no trigger in domain, use list and choose --skill")
    candidates = list(dict.fromkeys(explicit + [h["id"] for h in hits]))
    if fallback:
        candidates.append("reasoning-framing")
    roots, loaded, deferred = [], [], []
    for name in candidates:
        if name not in explicit and len(roots) >= limit:
            deferred.append({"id": name, "reason": "limit"})
            continue
        add = [k for k in closure(skills, [name]) if k not in loaded]
        cost = sum(len(heading(k, "body").encode()) + skills[k]["body"]["bytes"] for k in add)
        if name in deep:
            cost += len(heading(name, "guide").encode()) + skills[name]["guide"]["bytes"]
        if used + cost > budget:
            if name in explicit:
                raise ValueError(f"explicit selection requires at least {used + cost} bytes")
            deferred.append({"id": name, "reason": "budget"})
            continue
        roots.append(name)
        loaded.extend(add)
        used += cost
    if not roots:
        raise ValueError("no complete skill fits with policy, increase --budget")
    return {"roots": roots, "skills": loaded, "deep": list(dict.fromkeys(deep)),
            "bytes": used, "budget": budget, "fallback": fallback, "deferred": deferred,
            "evidence": hits, "add": [k for k in loaded if k not in active],
            "release": sorted(set(active) - set(loaded))}


def render(data, selection, root=ROOT):
    policy = read(root, "POLICY.md")
    if digest(policy) != data["policy"]:
        raise ValueError("policy drift")
    parts = [policy.strip()]
    for kind, names in (("body", selection["skills"]), ("guide", selection["deep"])):
        for name in names:
            if name not in data["skills"]:
                raise ValueError("unknown skill")
            if kind == "body":
                found, meta, value = unpack(read(root, f"skills/{name}/SKILL.md"))
                if name != found or any(meta[k] != data["skills"][name][k] for k in meta):
                    raise ValueError(f"metadata drift in {name}")
            else:
                value = read(root, f"skills/{name}/references/guide.md").strip()
            if digest(value) != data["skills"][name][kind]["sha256"]:
                raise ValueError(f"{kind} drift in {name}")
            parts.extend([heading(name, kind), value])
    result = "".join(parts) + "\n"
    if len(result.encode()) != selection["bytes"]:
        raise ValueError("rendered byte count differs from catalog")
    return result
