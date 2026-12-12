"""Oracle separates transactions at attempts where both directions succeed."""
from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from alternating_bit import State


class AlternatingBit(unittest.TestCase):
    def test_all_short_traces(self):
        cases = 0
        outcomes = list(product((False, True), repeat=2))
        for length in range(1, 7):
            for trace in product(outcomes, repeat=length):
                s = State()
                for end, pair in enumerate(trace, 1):
                    s.attempt(*pair)
                    prefix = trace[:end]
                    completions = [i for i, v in enumerate(prefix) if all(v)]
                    last = completions[-1] if completions else -1
                    pending = any(v[0] for v in prefix[last+1:])
                    self.assertEqual(s.confirmed, len(completions))
                    self.assertEqual(s.delivered, len(completions) + int(pending))
                    cases += 1
        self.assertEqual(cases, 30948)


if __name__ == "__main__":
    unittest.main()
