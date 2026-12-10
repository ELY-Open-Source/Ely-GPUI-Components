#!/usr/bin/env python3
"""Holds benches/budget.rs to its budgets; `--base DIR` also fails a regression past 10% over the base checked out in DIR."""
import json
import math
import os
import random
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RESULTS = ROOT / "target" / "criterion"
FRAME = 16e6
# Nanoseconds each bench may take: a 60 Hz frame, and the 2 MiB read with room for a slow runner (owner, T78).
BUDGETS = {
    "table_scroll_100k_rows": FRAME,
    "editor_typing_10k_lines": FRAME,
    "terminal_scrollback_10k_lines": FRAME,
    "markdown_read_2mib": 380e6,
}
REGRESSION = 0.10
# Fourteen rounds, seven with each side first; scripts/test_bench.py names the disturbances they hold against.
ROUNDS = 14
RESAMPLES = 10000
SEED = 0
BUILD = ["cargo", "bench", "-p", "ely-gpui-component", "--features", "test-support", "--bench", "budget"]
USAGE = "usage: bench.py [--base DIR]"


def order(rounds, first="base"):
    """Each round runs base and head back to back, the one first that ran second the round before."""
    second = "head" if first == "base" else "base"
    return [(first, second) if index % 2 == 0 else (second, first) for index in range(rounds)]


def combine(strata):
    """A second run p slower reads (1+r)(1+p) base first and (1+r)/(1+p) head first, so the strata's geometric mean is 1+r."""
    return math.sqrt(statistics.median(strata[0]) * statistics.median(strata[1]))


def judge(base, head, pairs):
    """Head's rise over base: the position-balanced estimate, and the lower bound of its 95% interval from rounds resampled within each stratum."""
    strata = {"base": [], "head": []}
    for before, took, pair in zip(base, head, pairs, strict=True):
        strata[pair[0]].append(took / before)
    groups = [strata["base"], strata["head"]]
    random_ = random.Random(SEED)
    draws = sorted(combine([random_.choices(group, k=len(group)) for group in groups]) for _ in range(RESAMPLES))
    return combine(groups) - 1, draws[int(0.025 * RESAMPLES)] - 1


def failures(name, budget, base, head, pairs):
    """The rule: any head run over budget, or a rise past 10% whose 95% interval lies above zero."""
    worst = max(head)
    line = f"bench: {name}: {worst / 1e6:.2f} ms at most, budget {budget / 1e6:.0f} ms"
    failed = []
    if worst > budget:
        failed.append(f"over budget: {name} {worst / 1e6:.2f} ms > {budget / 1e6:.0f} ms")
    if base is not None:
        rise, low = judge(base, head, pairs)
        line += f", {rise:+.1%} against base (95% lower bound {low:+.1%})"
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
        sys.exit(f"bench: no result at {path}; run cargo bench first")
    return json.loads(path.read_text(encoding="utf-8"))


def mean_of(path):
    """A run's mean time per iteration, from the samples criterion saved at path."""
    sample = read(path)
    return statistics.fmean(took / iters for took, iters in zip(sample["times"], sample["iters"], strict=True))


def checkout(tree):
    """The base's own git checkout with its own manifest; a folder inside head would build head and compare it with itself."""
    if not (tree / "Cargo.toml").is_file():
        sys.exit(f"bench: no Cargo.toml at {tree}; {USAGE}")
    found = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=tree, capture_output=True, text=True)
    if found.returncode != 0:
        sys.exit(f"bench: {tree} is in no git checkout: {found.stderr.strip()}; {USAGE}")
    top = Path(found.stdout.strip()).resolve()
    if top != tree.resolve() or top == ROOT:
        sys.exit(f"bench: {tree} is not a checkout of its own but part of {top}; {USAGE}")
    return top


def executable(tree):
    """Builds the bench of tree's own manifest and names its executable; a failed build shows cargo's diagnostics and exits."""
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target"))
    built = subprocess.run(
        BUILD + ["--manifest-path", str(tree / "Cargo.toml"), "--no-run", "--message-format=json-render-diagnostics"],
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
    """Builds base then head, runs them in alternating pairs and returns the pairs and each side's run means, round by round."""
    trees = {"base": checkout(base_tree), "head": ROOT}
    suffix = ".exe" if os.name == "nt" else ""
    bins = {side: build(tree, ROOT / "target" / "bench" / f"{side}{suffix}") for side, tree in trees.items()}
    if RESULTS.exists():
        shutil.rmtree(RESULTS)
    pairs = order(ROUNDS)
    means = {name: {"base": [], "head": []} for name in BUDGETS}
    for round_, pair in enumerate(pairs, start=1):
        for side in pair:
            print(f"bench: round {round_}: {side}", flush=True)
            # Each run writes into a folder of its own, so a sample it failed to write cannot be an earlier run's.
            home = RESULTS / f"{side}-{round_}"
            home.mkdir(parents=True)
            subprocess.run([bins[side], "--bench"], cwd=trees[side], env=dict(os.environ, CRITERION_HOME=str(home)), check=True)
            for name in BUDGETS:
                means[name][side].append(mean_of(home / name / "new" / "sample.json"))
    return {name: (sides["base"], sides["head"], pairs) for name, sides in means.items()}


def main(argv):
    base_tree = arguments(argv)
    if base_tree:
        measured = compare(base_tree)
    else:
        measured = {
            name: (None, [read(RESULTS / name / "new" / "estimates.json")["mean"]["point_estimate"]], None)
            for name in BUDGETS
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
