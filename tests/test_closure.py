import unittest

from examples.closure import TERMS, close


class Closure(unittest.TestCase):
    def test_forward_not_backward(self):
        candidates = [(0, 1), (2, 3), (4, 5), (6, 7)]
        for mask in range(16):
            p = close(TERMS, [pair for i, pair in enumerate(candidates) if mask & (1 << i)])
            self.assertEqual(p[0] == p[1], bool(mask & 1))
            self.assertEqual(p[2] == p[3], bool(mask & 3))
            self.assertEqual(p[4] == p[5], bool(mask & 5))
            self.assertEqual(p[6] == p[7], bool(mask & 11))
            self.assertNotEqual(p[6], p[8])

    def test_another_round_is_needed(self):
        ts = [("x", ()), ("y", ()), ("a", ()), ("b", ()),
              ("early", (2,)), ("early", (3,)), ("late", (0,)), ("late", (1,))]
        p = close(ts, [(2, 6), (3, 7), (0, 1)])
        self.assertEqual(p[4], p[5])

    def test_malformed_terms(self):
        with self.assertRaisesRegex(ValueError, "earlier terms"):
            close([("loop", (0,))], [])
        with self.assertRaisesRegex(ValueError, "out of range"):
            close(TERMS, [(-1, 0)])
