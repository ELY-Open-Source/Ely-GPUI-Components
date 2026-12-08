#!/usr/bin/env python3
"""Holds scripts/bench.py to its rule: the order, the 10% line, the interval and the budgets."""
import importlib.util
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("bench", Path(__file__).resolve().parent / "bench.py")
bench = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bench)

MS = 1e6
BUDGET = 16 * MS


def steady(ms, count=40):
    """Samples around ms, a hundredth apart, as a quiet runner gives."""
    return [(ms + (index % 5 - 2) * 0.01 * ms) * MS for index in range(count)]


class Order(unittest.TestCase):
    def test_each_side_runs_first_and_last_as_often(self):
        for rounds in (2, 4, 6):
            runs = bench.order(rounds)
            self.assertEqual(runs.count("base"), runs.count("head"))
            firsts = [runs[index] for index in range(0, len(runs), 2)]
            self.assertEqual(firsts.count("base"), firsts.count("head"))

    def test_two_rounds_are_abba(self):
        self.assertEqual(bench.order(2), ["base", "head", "head", "base"])


class Rule(unittest.TestCase):
    def test_the_same_times_pass(self):
        _, failed = bench.failures("case", BUDGET, steady(1.0), steady(1.0))
        self.assertEqual(failed, [])

    def test_nine_percent_slower_passes(self):
        _, failed = bench.failures("case", BUDGET, steady(1.0), steady(1.09))
        self.assertEqual(failed, [])

    def test_eleven_percent_slower_fails(self):
        _, failed = bench.failures("case", BUDGET, steady(1.0), steady(1.11))
        self.assertEqual(failed, ["regression: case +11.0% against base"])

    def test_a_rise_whose_interval_reaches_zero_passes(self):
        base = [1.0 * MS, 3.0 * MS] * 20
        head = [0.2 * MS, 4.6 * MS] * 20
        rise, low = bench.judge(base, head)
        self.assertGreater(rise, bench.REGRESSION)
        self.assertLessEqual(low, 0)
        _, failed = bench.failures("case", BUDGET, base, head)
        self.assertEqual(failed, [])

    def test_faster_passes(self):
        _, failed = bench.failures("case", BUDGET, steady(1.0), steady(0.3))
        self.assertEqual(failed, [])

    def test_over_budget_fails_with_or_without_a_base(self):
        for base in (None, steady(17.0)):
            _, failed = bench.failures("case", BUDGET, base, steady(17.0))
            self.assertEqual(failed, ["over budget: case 17.00 ms > 16 ms"])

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


if __name__ == "__main__":
    unittest.main()
