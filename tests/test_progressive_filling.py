"""Compare against lexicographic optimization over all grid-feasible vectors."""
from itertools import product
from pathlib import Path
import sys, unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from progressive_filling import fill

class TestFill(unittest.TestCase):
    def test_grid(self):
        checks=0
        for a,b in product(range(1,8),repeat=2):
            if a|b != 7:
                continue
            flags=[[bool(mask & (1<<i)) for i in range(3)] for mask in (a,b)]
            for c,d in product(range(3),repeat=2):
                best=(-1,-1,-1)
                for x in product(range(6*max(c,d)+1),repeat=3):
                    if all(sum(v for i,v in enumerate(x) if mask & (1<<i)) <= 6*k
                           for mask,k in ((a,c),(b,d))):
                        best=max(best,tuple(sorted(x)))
                rates=fill(flags,[c,d])
                for row, cap in zip(flags,(c,d)):
                    self.assertLessEqual(sum(v for v,on in zip(rates,row) if on),cap+1e-10)
                for x,y in zip(sorted(rates),best):
                    self.assertAlmostEqual(6*x,y)
                checks+=1
        self.assertEqual(checks,225)

    def test_bad(self):
        for rows,caps in (([],[]),([[False]],[1]),([[True]],[float('nan')]),
                          ([[True],[True,False]],[1,1]),([[True]],[-1])):
            with self.assertRaises(ValueError):
                fill(rows,caps)

if __name__=="__main__":
    unittest.main()
