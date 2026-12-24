"""Command line for a checkout or a project-local runtime."""

import argparse
import json
import sys
from datetime import date
from pathlib import Path

sys.dont_write_bytecode = True
if not __package__:
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from ei import __version__
from ei.catalog import catalog, validate, write_index
from ei.router import render, select


def cli():
    parser = argparse.ArgumentParser(prog="ei", description=__doc__)
    parser.add_argument("--version", action="version", version=__version__)
    commands = parser.add_subparsers(dest="cmd", required=True)
    commands.add_parser("index", help="rebuild the index from reviewed sources")
    commands.add_parser("validate", help="audit all content and dependencies")
    listing = commands.add_parser("list", help="list domains, or descriptions for one domain")
    listing.add_argument("--domain")
    audit = commands.add_parser("audit", help="list review dates past their freshness threshold")
    audit.add_argument("--days", type=int, default=180)
    audit.add_argument("--as-of", type=date.fromisoformat, default=date.today())
    for name, summary in (("route", "preview the plan"), ("load", "emit selected Markdown")):
        sub = commands.add_parser(name, help=summary)
        sub.add_argument("task", nargs="?", default="")
        sub.add_argument("--skill", action="append", default=[], help="require this ID, repeatable")
        sub.add_argument("--deep", action="append", default=[], help="require ID and guide, repeatable")
        sub.add_argument("--domain", help="filter automatic matches only")
        sub.add_argument("--budget", type=int, default=8500, help="maximum rendered UTF-8 bytes")
        sub.add_argument("--limit", type=int, default=3, help="root count, explicit IDs always included")
        if name == "route":
            sub.add_argument("--active", action="append", default=[], help="retained skill ID, repeatable")
            sub.add_argument("--json", action="store_true")
    args = parser.parse_args()
    if args.cmd in {"index", "validate"}:
        if args.cmd == "index":
            write_index()
        data = validate()
        print(f"Validated {len(data['skills'])} skills in {len(data['domains'])} domains.")
        return 0
    data = catalog()
    if args.cmd == "list":
        if args.domain:
            if args.domain not in data["domains"]:
                parser.error("unknown domain")
            for key in data["domains"][args.domain]:
                print(key, "-", data["skills"][key]["description"])
        else:
            for key, ids in data["domains"].items():
                print(key, len(ids))
    elif args.cmd == "audit":
        if args.days < 1:
            parser.error("days must be positive")
        due = {}
        for key, record in data["skills"].items():
            age = (args.as_of - date.fromisoformat(record["reviewed"])).days
            if age < 0 or age >= args.days:
                due[key] = {"age_days": age, "reviewed": record["reviewed"]}
        print(json.dumps(due, indent=2))
        return int(bool(due))
    else:
        if not (args.task.strip() or args.skill or args.deep):
            parser.error("supply a task, --skill or --deep")
        plan = select(data, args.task, include=args.skill, deep=args.deep,
                      active=getattr(args, "active", []), domain=args.domain,
                      limit=args.limit, budget=args.budget)
        if args.cmd == "load":
            content = render(data, plan)
            if plan["deferred"]:
                print("Deferred: " + ", ".join(item["id"] for item in plan["deferred"]), file=sys.stderr)
            sys.stdout.buffer.write(content.encode())
        elif args.json:
            print(json.dumps(plan, indent=2, ensure_ascii=False))
        else:
            print(" -> ".join(plan["skills"]), f"({plan['bytes']} bytes)")
            for item in plan["deferred"]:
                print("Deferred", item["id"], item["reason"])
            if plan["release"]:
                print("Release", *plan["release"])
    return 0


if __name__ == "__main__":
    try:
        sys.exit(cli())
    except (OSError, ValueError, KeyError, TypeError) as exc:
        sys.exit(f"ei: {exc}")
