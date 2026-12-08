#!/usr/bin/env python3
"""Holds scripts/bench.py to its rule: the order, drift, position, the 10% line, the budgets, its arguments, the base, the runs and a failed build."""
import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("bench", Path(__file__).resolve().parent / "bench.py")
bench = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bench)

MS = 1e6
BUDGET = 16 * MS


def runs(head_over_base, slow, first="base"):
    """Base and head run means and the pairs, in bench.order's sequence, each run multiplied by slow(its place in time)."""
    pairs = bench.order(bench.ROUNDS, first)
    base, head = [], []
    at = 0
    for pair in pairs:
        for side in pair:
            took = MS * (head_over_base if side == "head" else 1.0) * slow(at)
            (head if side == "head" else base).append(took)
            at += 1
    return base, head, pairs


def regressed(base, head, pairs):
    _, failed = bench.failures("case", BUDGET, base, head, pairs)
    return any(line.startswith("regression") for line in failed)


def second_slow(by):
    return lambda at: by if at % 2 else 1.0


SLOTS = 2 * bench.ROUNDS


class Order(unittest.TestCase):
    def test_each_side_runs_first_in_exactly_half_the_rounds(self):
        for first in ("base", "head"):
            firsts = [pair[0] for pair in bench.order(bench.ROUNDS, first)]
            self.assertEqual(bench.ROUNDS % 2, 0)
            self.assertEqual(firsts.count("base"), firsts.count("head"))
            self.assertTrue(all(sorted(pair) == ["base", "head"] for pair in bench.order(bench.ROUNDS, first)))

    def test_the_reviewers_real_eleven_percent_with_the_second_run_six_percent_slow_fails_whichever_side_starts(self):
        for first in ("base", "head"):
            base, head, pairs = runs(1.11, second_slow(1.06), first)
            rise, low = bench.judge(base, head, pairs)
            self.assertAlmostEqual(rise, 0.11, places=9, msg=first)
            self.assertGreater(low, 0, first)
            self.assertTrue(regressed(base, head, pairs), first)

    def test_any_position_effect_up_to_twenty_percent_reports_nothing_on_one_program(self):
        for first in ("base", "head"):
            for percent in range(-20, 21):
                base, head, pairs = runs(1.0, second_slow(1 + percent / 100), first)
                self.assertAlmostEqual(bench.judge(base, head, pairs)[0], 0.0, places=9, msg=(first, percent))
                self.assertFalse(regressed(base, head, pairs), (first, percent))

    def test_the_reviewers_middle_runs_twenty_percent_slow_report_nothing_on_one_program(self):
        middle = {SLOTS // 2 - 1, SLOTS // 2}
        for first in ("base", "head"):
            self.assertFalse(regressed(*runs(1.0, lambda at: 1.2 if at in middle else 1.0, first)), first)

    def test_any_stretch_of_time_twenty_percent_slow_reports_nothing_on_one_program(self):
        for start in range(SLOTS):
            for end in range(start + 1, SLOTS + 1):
                slow = lambda at, start=start, end=end: 1.2 if start <= at < end else 1.0
                for first in ("base", "head"):
                    self.assertFalse(regressed(*runs(1.0, slow, first)), (start, end, first))

    def test_a_steady_drift_reports_nothing_on_one_program(self):
        for step in (0.02, -0.02):
            for first in ("base", "head"):
                self.assertFalse(regressed(*runs(1.0, lambda at, step=step: 1 + step * at, first)), (step, first))

    def test_the_reviewers_slow_last_base_keeps_a_real_eleven_percent_over_the_line(self):
        for first in ("base", "head"):
            last_base = max(at for at in range(SLOTS) if runs_side(at, first) == "base")
            self.assertTrue(regressed(*runs(1.11, lambda at: 1.1 if at == last_base else 1.0, first)), first)

    def test_any_one_run_off_by_up_to_twice_keeps_a_real_eleven_percent_over_the_line(self):
        for slow_at in range(SLOTS):
            for by in (0.5, 0.7, 1.1, 1.3, 2.0):
                for first in ("base", "head"):
                    slow = lambda at, slow_at=slow_at, by=by: by if at == slow_at else 1.0
                    self.assertTrue(regressed(*runs(1.11, slow, first)), (slow_at, by, first))


def runs_side(at, first):
    return [side for pair in bench.order(bench.ROUNDS, first) for side in pair][at]


class Rule(unittest.TestCase):
    def test_the_same_times_pass(self):
        self.assertFalse(regressed(*runs(1.0, lambda at: 1.0)))

    def test_nine_percent_slower_passes(self):
        for first in ("base", "head"):
            self.assertFalse(regressed(*runs(1.09, lambda at: 1.0, first)), first)

    def test_eleven_percent_slower_fails(self):
        for first in ("base", "head"):
            _, failed = bench.failures("case", BUDGET, *runs(1.11, lambda at: 1.0, first))
            self.assertEqual(failed, ["regression: case +11.0% against base"], first)

    def test_the_reviewers_rounds_at_eleven_percent_and_one_at_minus_one_fail(self):
        for first in ("base", "head"):
            pairs = bench.order(bench.ROUNDS, first)
            for low_round in range(bench.ROUNDS):
                base = [MS] * bench.ROUNDS
                head = [(0.99 if index == low_round else 1.11) * MS for index in range(bench.ROUNDS)]
                self.assertTrue(regressed(base, head, pairs), (first, low_round))

    def test_the_interval_is_the_same_on_every_call(self):
        base, head, pairs = runs(1.11, lambda at: 1.0 + 0.03 * ((at * 7) % 5 - 2), "base")
        self.assertEqual(bench.judge(base, head, pairs), bench.judge(base, head, pairs))

    def test_faster_passes(self):
        self.assertFalse(regressed(*runs(0.3, lambda at: 1.0)))

    def test_one_head_run_over_budget_fails_though_the_mean_is_under(self):
        for base in (None, [17 * MS, 15 * MS]):
            _, failed = bench.failures("case", BUDGET, base, [17 * MS, 15 * MS], bench.order(2))
            self.assertIn("over budget: case 17.00 ms > 16 ms", failed)

    def test_the_reviewers_340_and_310_ms_read_fails_its_330_ms_budget(self):
        _, failed = bench.failures("read", 330 * MS, None, [340 * MS, 310 * MS], None)
        self.assertEqual(failed, ["over budget: read 340.00 ms > 330 ms"])

    def test_the_line_and_budgets_hold(self):
        self.assertEqual(bench.REGRESSION, 0.10)
        self.assertEqual(
            bench.BUDGETS,
            {
                "table_scroll_100k_rows": 16e6,
                "editor_typing_10k_lines": 16e6,
                "terminal_scrollback_10k_lines": 16e6,
                "markdown_read_2mib": 330e6,
            },
        )


class Arguments(unittest.TestCase):
    def test_none_or_a_base(self):
        self.assertIsNone(bench.arguments([]))
        self.assertEqual(bench.arguments(["--base", "base"]), Path("base"))

    def test_the_old_against_flag_and_anything_else_fail(self):
        for argv in (["--against", "base"], ["--base"], ["--base", "a", "--against", "b"], ["base"]):
            with self.assertRaises(SystemExit) as exit_:
                bench.arguments(argv)
            self.assertIn("unknown arguments", str(exit_.exception.code), argv)


def scratch():
    """A folder under target/, which git ignores, so the tests write nothing outside the project."""
    (bench.ROOT / "target").mkdir(exist_ok=True)
    return tempfile.TemporaryDirectory(dir=bench.ROOT / "target")


class Checkout(unittest.TestCase):
    def test_a_crate_inside_head_or_head_itself_is_refused(self):
        for tree in (bench.ROOT / "crates" / "ely-core", bench.ROOT):
            with self.assertRaises(SystemExit) as exit_:
                bench.checkout(tree)
            self.assertIn("not a checkout of its own", str(exit_.exception.code), tree)

    def test_a_missing_base_or_one_without_a_manifest_is_refused(self):
        with scratch() as folder:
            subprocess.run(["git", "init", "-q", folder], check=True)
            for tree in (bench.ROOT / "target" / "no-such-base", Path(folder)):
                with self.assertRaises(SystemExit) as exit_:
                    bench.checkout(tree)
                self.assertIn("no Cargo.toml at", str(exit_.exception.code), tree)

    def test_a_manifest_in_no_git_checkout_is_refused(self):
        with scratch() as folder, unittest.mock.patch.dict(os.environ, GIT_CEILING_DIRECTORIES=str(Path(folder).parent)):
            (Path(folder) / "Cargo.toml").write_text("", encoding="utf-8")
            with self.assertRaises(SystemExit) as exit_:
                bench.checkout(Path(folder))
            self.assertIn("is in no git checkout", str(exit_.exception.code))

    def test_a_checkout_of_its_own_with_a_manifest_is_the_base(self):
        with scratch() as folder:
            subprocess.run(["git", "init", "-q", folder], check=True)
            (Path(folder) / "Cargo.toml").write_text("", encoding="utf-8")
            self.assertEqual(bench.checkout(Path(folder)), Path(folder).resolve())


class Compare(unittest.TestCase):
    """compare's launches, with the builds and the bench executables replaced by a recorder."""

    def launch(self, skip=None):
        launches = []

        def run(argv, cwd, env, check):
            side = Path(argv[0]).stem
            launches.append(side)
            if (side, len(launches)) == skip:
                return
            for name in bench.BUDGETS:
                folder = Path(env["CRITERION_HOME"]) / name / "new"
                folder.mkdir(parents=True)
                took = 1000 * len(launches) * (2 if side == "head" else 1)
                (folder / "sample.json").write_text(json.dumps({"times": [took], "iters": [1]}), encoding="utf-8")

        saved = bench.RESULTS, bench.build, bench.checkout, bench.subprocess.run
        with scratch() as folder:
            bench.RESULTS = Path(folder) / "criterion"
            bench.build = lambda tree, out: out
            bench.checkout = lambda tree: tree
            bench.subprocess.run = run
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    return launches, bench.compare(Path(folder))
            finally:
                bench.RESULTS, bench.build, bench.checkout, bench.subprocess.run = saved

    def test_the_runs_launch_in_the_order_and_each_round_reads_its_own_pair(self):
        launches, measured = self.launch()
        pairs = bench.order(bench.ROUNDS)
        self.assertEqual(launches, [side for pair in pairs for side in pair])
        for name in bench.BUDGETS:
            base, head, got = measured[name]
            self.assertEqual(got, pairs)
            for index, pair in enumerate(pairs):
                at = 2 * index + 1
                spots = {pair[0]: at, pair[1]: at + 1}
                self.assertEqual(base[index], 1000 * spots["base"], (name, index))
                self.assertEqual(head[index], 2000 * spots["head"], (name, index))

    def test_a_run_that_saved_nothing_fails_though_an_earlier_run_saved_its_samples(self):
        with self.assertRaises(SystemExit) as exit_:
            self.launch(skip=("head", 3))
        self.assertIn("no result at", str(exit_.exception.code))


class Build(unittest.TestCase):
    def test_a_failed_build_prints_the_compilers_stderr_and_exits(self):
        failing = [sys.executable, "-c", "import sys; sys.stderr.write('error[E0425]: cannot find x\\n'); sys.exit(101)"]
        old, bench.BUILD = bench.BUILD, failing
        shown = io.StringIO()
        try:
            with contextlib.redirect_stderr(shown), self.assertRaises(SystemExit) as exit_:
                bench.executable(Path(__file__).resolve().parent)
        finally:
            bench.BUILD = old
        self.assertIn("error[E0425]: cannot find x", shown.getvalue())
        self.assertIn("exit 101", str(exit_.exception.code))


if __name__ == "__main__":
    unittest.main()
