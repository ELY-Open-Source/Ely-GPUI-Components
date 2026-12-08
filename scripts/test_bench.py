#!/usr/bin/env python3
"""Holds scripts/bench.py to its rule: the order, drift, the 10% line, the budgets, its arguments and a failed build."""
import contextlib
import importlib.util
import io
import sys
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("bench", Path(__file__).resolve().parent / "bench.py")
bench = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bench)

MS = 1e6
BUDGET = 16 * MS


def runs(head_over_base, slow):
    """Base and head run means in bench.order's sequence, each run multiplied by slow(its place in time)."""
    base, head = [], []
    at = 0
    for pair in bench.order(bench.ROUNDS):
        for side in pair:
            took = MS * (head_over_base if side == "head" else 1.0) * slow(at)
            (head if side == "head" else base).append(took)
            at += 1
    return base, head


def regressed(base, head):
    _, failed = bench.failures("case", BUDGET, base, head)
    return any(line.startswith("regression") for line in failed)


SLOTS = 2 * bench.ROUNDS


class Order(unittest.TestCase):
    def test_each_side_runs_first_as_often_as_it_can(self):
        firsts = [pair[0] for pair in bench.order(bench.ROUNDS)]
        self.assertLessEqual(abs(firsts.count("base") - firsts.count("head")), 1)
        self.assertTrue(all(sorted(pair) == ["base", "head"] for pair in bench.order(bench.ROUNDS)))

    def test_the_reviewers_middle_runs_twenty_percent_slow_report_nothing_on_one_program(self):
        middle = {SLOTS // 2 - 1, SLOTS // 2}
        self.assertFalse(regressed(*runs(1.0, lambda at: 1.2 if at in middle else 1.0)))

    def test_any_stretch_of_time_twenty_percent_slow_reports_nothing_on_one_program(self):
        for start in range(SLOTS):
            for end in range(start + 1, SLOTS + 1):
                slow = lambda at, start=start, end=end: 1.2 if start <= at < end else 1.0
                self.assertFalse(regressed(*runs(1.0, slow)), (start, end))

    def test_a_steady_drift_reports_nothing_on_one_program(self):
        for step in (0.02, -0.02):
            self.assertFalse(regressed(*runs(1.0, lambda at, step=step: 1 + step * at)), step)

    def test_the_reviewers_slow_last_base_keeps_a_real_eleven_percent_over_the_line(self):
        last_base = max(at for at in range(SLOTS) if runs_side(at) == "base")
        base, head = runs(1.11, lambda at: 1.1 if at == last_base else 1.0)
        self.assertTrue(regressed(base, head))

    def test_any_one_run_ten_percent_slow_keeps_a_real_eleven_percent_over_the_line(self):
        for slow_at in range(SLOTS):
            base, head = runs(1.11, lambda at, slow_at=slow_at: 1.1 if at == slow_at else 1.0)
            self.assertTrue(regressed(base, head), slow_at)


def runs_side(at):
    return [side for pair in bench.order(bench.ROUNDS) for side in pair][at]


class Rule(unittest.TestCase):
    def test_the_same_times_pass(self):
        self.assertFalse(regressed(*runs(1.0, lambda at: 1.0)))

    def test_nine_percent_slower_passes(self):
        self.assertFalse(regressed(*runs(1.09, lambda at: 1.0)))

    def test_eleven_percent_slower_fails(self):
        _, failed = bench.failures("case", BUDGET, *runs(1.11, lambda at: 1.0))
        self.assertEqual(failed, ["regression: case +11.0% against base"])

    def test_a_rise_with_one_round_at_or_below_zero_passes(self):
        base = [MS] * bench.ROUNDS
        head = [1.2 * MS] * (bench.ROUNDS - 1) + [MS]
        self.assertFalse(regressed(base, head))

    def test_faster_passes(self):
        self.assertFalse(regressed(*runs(0.3, lambda at: 1.0)))

    def test_one_head_run_over_budget_fails_though_the_mean_is_under(self):
        for base in (None, [17 * MS, 15 * MS]):
            _, failed = bench.failures("case", BUDGET, base, [17 * MS, 15 * MS])
            self.assertIn("over budget: case 17.00 ms > 16 ms", failed)

    def test_the_reviewers_340_and_310_ms_read_fails_its_330_ms_budget(self):
        _, failed = bench.failures("read", 330 * MS, None, [340 * MS, 310 * MS])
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
