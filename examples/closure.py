"""Congruence closure over a finite, topologically ordered table of ground terms."""

# An entry is (function symbol, argument indices); constants are nullary.
TERMS = [
    ("north", ()), ("south", ()),
    ("normalize", (0,)), ("normalize", (1,)),
    ("pair", (2, 0)), ("pair", (3, 1)),
    ("archive", (2,)), ("archive", (3,)),
    ("archive", ()),  # distinct signature: arity zero
]


def close(terms, equations):
    n = len(terms)
    if any(not 0 <= arg < i for i, (_, args) in enumerate(terms) for arg in args):
        raise ValueError("argument indices must refer to earlier terms")
    parent = list(range(n))

    def root(x):
        while x != parent[x]:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    def merge(a, b):
        x, y = root(a), root(b)
        if x == y:
            return False
        parent[max(x, y)] = min(x, y)
        return True

    for a, b in equations:
        if not (0 <= a < n and 0 <= b < n):
            raise ValueError("equation index out of range")
        merge(a, b)

    while True:
        signatures = {}
        changed = False
        for i, (symbol, args) in enumerate(terms):
            key = (symbol, tuple(map(root, args)))
            if key in signatures:
                changed = merge(signatures[key], i) or changed
            else:
                signatures[key] = i
        if not changed:
            return tuple(root(i) for i in range(n))


def demo():
    p = close(TERMS, [(0, 1)])
    print(f"pair outputs equal: {str(p[4] == p[5]).lower()}")
    p = close(TERMS, [(2, 3)])
    print(f"equal outputs imply equal inputs: {str(p[0] == p[1]).lower()}")


if __name__ == "__main__":
    demo()
