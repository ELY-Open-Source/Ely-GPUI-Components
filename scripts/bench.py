#!/usr/bin/env python3
"""Holds benches/budget.rs to its budgets; `--base DIR` also fails a regression past 10% over the base checked out in DIR."""
import json
import os
import random
import shutil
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
ROUNDS = 2
RESAMPLES = 10000
BUILD = ["cargo", "bench", "-p", "ely-gpui-component", "--features", "test-support", "--bench", "budget"]


def order(rounds):
    """Base and head in ABBA pairs, so each runs first and last as often as the other."""
    pair = [("base", "head"), ("head", "base")]
    return [side for index in range(rounds) for side in pair[index % 2]]


def mean(values):
    return sum(values) / len(values)


def judge(base, head, seed=0):
    """Head's rise over base in mean time per iteration, and the lower bound of its 95% bootstrap interval."""
    rise = mean(head) / mean(base) - 1
    pick = random.Random(seed).choices
    rises = sorted(
        mean(pick(head, k=len(head))) / mean(pick(base, k=len(base))) - 1 for _ in range(RESAMPLES)
    )
    return rise, rises[int(RESAMPLES * 0.025)]


def failures(name, budget, base, head):
    """The rule: over budget, or more than 10% slower than base with the interval above zero."""
    took = mean(head)
    line = f"bench: {name}: {took / 1e6:.2f} ms, budget {budget / 1e6:.0f} ms"
    failed = []
    if took > budget:
        failed.append(f"over budget: {name} {took / 1e6:.2f} ms > {budget / 1e6:.0f} ms")
    if base is not None:
        rise, low = judge(base, head)
        line += f", {rise:+.1%} against base (lower bound {low:+.1%})"
        if rise > REGRESSION and low > 0:
            failed.append(f"regression: {name} {rise:+.1%} against base")
    return line, failed


def read(path):
    if not path.is_file():
        sys.exit(f"bench: no result at {path.relative_to(ROOT)}; run cargo bench first")
    return json.loads(path.read_text(encoding="utf-8"))


def samples(name, baselines):
    """Every sample's time per iteration across the named criterion baselines."""
    times = []
    for baseline in baselines:
        sample = read(RESULTS / name / baseline / "sample.json")
        times += [took / iters for took, iters in zip(sample["times"], sample["iters"])]
    return times


def build(tree, out):
    """Builds tree's bench and copies it to out, so the next build cannot replace it."""
    # Cargo keys a path crate by its place in the workspace, so both trees share fingerprints; fresh times rebuild this one.
    files = subprocess.run(["git", "ls-files", "-z"], cwd=tree, check=True, capture_output=True).stdout
    now = time.time()
    for file in files.decode("utf-8").split("\0"):
        if file and (tree / file).is_file():
            os.utime(tree / file, (now, now))
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target"))
    built = subprocess.run(
        BUILD + ["--no-run", "--message-format=json"], cwd=tree, env=env, check=True, capture_output=True, text=True
    ).stdout
    for line in built.splitlines():
        artifact = json.loads(line) if line.startswith("{") else {}
        if artifact.get("reason") == "compiler-artifact" and artifact["target"]["name"] == "budget":
            if artifact.get("executable"):
                out.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(artifact["executable"], out)
                return out
    sys.exit(f"bench: cargo built no budget bench in {tree}")


def compare(base_tree):
    """Builds base then head, runs them in ABBA order and judges head against base on the pooled samples."""
    trees = {"base": base_tree.resolve(), "head": ROOT}
    suffix = ".exe" if os.name == "nt" else ""
    bins = {side: build(tree, ROOT / "target" / "bench" / f"{side}{suffix}") for side, tree in trees.items()}
    shutil.rmtree(RESULTS, ignore_errors=True)
    env = dict(os.environ, CRITERION_HOME=str(RESULTS))
    runs = {"base": [], "head": []}
    for side in order(ROUNDS):
        baseline = f"{side}-{len(runs[side]) + 1}"
        print(f"bench: running {side} as {baseline}", flush=True)
        subprocess.run([bins[side], "--bench", "--save-baseline", baseline], cwd=trees[side], env=env, check=True)
        runs[side].append(baseline)
    return {name: (samples(name, runs["base"]), samples(name, runs["head"])) for name in BUDGETS}


def main():
    base_tree = Path(sys.argv[sys.argv.index("--base") + 1]) if "--base" in sys.argv else None
    if base_tree:
        measured = compare(base_tree)
    else:
        measured = {name: (None, [read(RESULTS / name / "new" / "estimates.json")["mean"]["point_estimate"]]) for name in BUDGETS}
    failed = []
    for name, budget in BUDGETS.items():
        line, more = failures(name, budget, *measured[name])
        print(line)
        failed += more
    if failed:
        print("\n".join(failed))
        sys.exit(f"bench: {len(failed)} failed")


if __name__ == "__main__":
    main()
