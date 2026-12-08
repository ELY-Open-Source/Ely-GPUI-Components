#!/usr/bin/env python3
"""Holds benches/budget.rs to its budgets; `--base DIR` also fails a regression past 10% over the base checked out in DIR."""
import json
import os
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RESULTS = ROOT / "target" / "criterion"
FRAME = 16e6
# Nanoseconds each bench may take: a 60 Hz frame, and crates/ely-documents/AGENTS.md's 2 MiB read.
BUDGETS = {
    "table_scroll_100k_rows": FRAME,
    "editor_typing_10k_lines": FRAME,
    "terminal_scrollback_10k_lines": FRAME,
    "markdown_read_2mib": 330e6,
}
REGRESSION = 0.10
# Five rounds: the median outlasts two rounds disturbed, and all five above zero happen by chance 1 time in 32.
ROUNDS = 5
BUILD = ["cargo", "bench", "-p", "ely-gpui-component", "--features", "test-support", "--bench", "budget"]
USAGE = "usage: bench.py [--base DIR]"


def order(rounds):
    """Each round runs base and head back to back, the one first that ran second the round before."""
    return [("base", "head") if index % 2 == 0 else ("head", "base") for index in range(rounds)]


def judge(base, head):
    """Head's rise over base from each round's pair: the median, and the smallest as its lower bound."""
    rises = [took / before - 1 for before, took in zip(base, head, strict=True)]
    return statistics.median(rises), min(rises)


def failures(name, budget, base, head):
    """The rule: any head run over budget, or a median rise past 10% with every round's rise above zero."""
    worst = max(head)
    line = f"bench: {name}: {worst / 1e6:.2f} ms at most, budget {budget / 1e6:.0f} ms"
    failed = []
    if worst > budget:
        failed.append(f"over budget: {name} {worst / 1e6:.2f} ms > {budget / 1e6:.0f} ms")
    if base is not None:
        rise, low = judge(base, head)
        line += f", {rise:+.1%} against base (lowest round {low:+.1%})"
        if rise > REGRESSION and low > 0:
            failed.append(f"regression: {name} {rise:+.1%} against base")
    return line, failed


def arguments(argv):
    """The base tree, or None; anything else is refused, so no flag can skip the baseline unseen."""
    if not argv:
        return None
    if len(argv) == 2 and argv[0] == "--base":
        return Path(argv[1])
    sys.exit(f"bench: unknown arguments {' '.join(argv)}; {USAGE}")


def read(path):
    if not path.is_file():
        sys.exit(f"bench: no result at {path.relative_to(ROOT)}; run cargo bench first")
    return json.loads(path.read_text(encoding="utf-8"))


def mean_of(name, baseline):
    """A run's mean time per iteration, from the samples criterion saved under baseline."""
    sample = read(RESULTS / name / baseline / "sample.json")
    return statistics.fmean(took / iters for took, iters in zip(sample["times"], sample["iters"], strict=True))


def executable(tree):
    """Builds tree's bench and names its executable; a failed build shows cargo's diagnostics and exits."""
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target"))
    built = subprocess.run(
        BUILD + ["--no-run", "--message-format=json-render-diagnostics"],
        cwd=tree,
        env=env,
        capture_output=True,
        text=True,
    )
    sys.stderr.write(built.stderr)
    if built.returncode != 0:
        sys.exit(f"bench: cargo could not build the bench in {tree} (exit {built.returncode})")
    for line in built.stdout.splitlines():
        artifact = json.loads(line) if line.startswith("{") else {}
        if artifact.get("reason") == "compiler-artifact" and artifact["target"]["name"] == "budget":
            if artifact.get("executable"):
                return Path(artifact["executable"])
    sys.exit(f"bench: cargo built no budget bench in {tree}")


def build(tree, out):
    """Builds tree's bench and copies it to out, so the next build cannot replace it."""
    # Cargo keys a path crate by its place in the workspace, so both trees share fingerprints; fresh times rebuild this one.
    files = subprocess.run(["git", "ls-files", "-z"], cwd=tree, check=True, capture_output=True).stdout
    now = time.time()
    for file in files.decode("utf-8").split("\0"):
        if file and (tree / file).is_file():
            os.utime(tree / file, (now, now))
    out.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(executable(tree), out)
    return out


def compare(base_tree):
    """Builds base then head, runs them in alternating pairs and returns each side's run means, round by round."""
    trees = {"base": base_tree.resolve(), "head": ROOT}
    suffix = ".exe" if os.name == "nt" else ""
    bins = {side: build(tree, ROOT / "target" / "bench" / f"{side}{suffix}") for side, tree in trees.items()}
    shutil.rmtree(RESULTS, ignore_errors=True)
    env = dict(os.environ, CRITERION_HOME=str(RESULTS))
    for round_, pair in enumerate(order(ROUNDS), start=1):
        for side in pair:
            print(f"bench: round {round_}: {side}", flush=True)
            run = [bins[side], "--bench", "--save-baseline", f"{side}-{round_}"]
            subprocess.run(run, cwd=trees[side], env=env, check=True)
    rounds = range(1, ROUNDS + 1)
    return {
        name: ([mean_of(name, f"base-{n}") for n in rounds], [mean_of(name, f"head-{n}") for n in rounds])
        for name in BUDGETS
    }


def main(argv):
    base_tree = arguments(argv)
    if base_tree:
        measured = compare(base_tree)
    else:
        measured = {
            name: (None, [read(RESULTS / name / "new" / "estimates.json")["mean"]["point_estimate"]]) for name in BUDGETS
        }
    failed = []
    for name, budget in BUDGETS.items():
        line, more = failures(name, budget, *measured[name])
        print(line)
        failed += more
    if failed:
        print("\n".join(failed))
        sys.exit(f"bench: {len(failed)} failed")


if __name__ == "__main__":
    main(sys.argv[1:])
