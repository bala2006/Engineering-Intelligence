"""Run the offline paired benchmark protocol from benchmarks/README.md."""

import argparse
import json
import platform
import subprocess
import sys
from pathlib import Path

from .report import report
from .suite import FILES, check, load_context, prepare, task


def main():
    parser = argparse.ArgumentParser(description=__doc__, prog="python -m benchmarks")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list", help="list the exercises")
    setup = commands.add_parser("prepare", help="write two fresh copies and one loader output")
    setup.add_argument("case", choices=sorted(FILES))
    setup.add_argument("directory", type=Path)
    run = commands.add_parser("check", help="execute reviewed submissions in a trusted environment")
    run.add_argument("directory", type=Path)
    show = commands.add_parser("report", help="produce paired scores after human review")
    show.add_argument("directories", nargs="+", type=Path)
    timing = commands.add_parser("overhead", help="time the local loader, without agent runs")
    timing.add_argument("--repeat", type=int, default=1)
    args = parser.parse_args()
    if args.command == "list":
        for case in FILES:
            print(case.ljust(14), task(case).partition(". ")[0])
        return 0
    if args.command == "prepare":
        prepare(args.case, args.directory)
        print(f"Prepared {args.directory}. Keep assignment.json private. See benchmarks/README.md.")
        return 0
    if args.command == "check":
        data = check(args.directory)
        print(json.dumps(data, indent=2))
        return int(any(any(result["tests"].values()) for result in data.values()))
    if args.command == "report":
        data = report(args.directories)
    else:
        if args.repeat < 1:
            parser.error("--repeat must be positive")
        data = {"python": platform.python_version(), "platform": platform.platform(),
                "samples": [{"case": case, **load_context(case)[1]}
                            for _ in range(args.repeat) for case in FILES]}
    print(json.dumps(data, indent=2, allow_nan=False))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, KeyError, TypeError, subprocess.SubprocessError) as error:
        sys.exit(f"benchmark error: {error}")
