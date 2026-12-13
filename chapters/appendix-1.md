# Appendix 1 · Mathematical background

The [publisher’s overview](https://www.cambridge.org/core/books/abs/handbook-of-practical-logic-and-automated-reasoning/mathematical-background/52D934802B55B9C3934D0E596473C2CD) describes this appendix as a reference. The headings below are editorial study aids.

## Learning goals

- Turn each logical form (∀, ∃, →, ⇔, ¬) into a concrete proof obligation.
- Check properties of relations and functions; relate equivalence relations to partitions; recognise partial, total and well-founded orders.
- Prove sets countable by enumeration and uncountable by Cantor's diagonal argument.
- Write ordinary, strong, structural and well-founded induction proofs and justify recursive definitions.
- State and prove König's lemma and know where it is used (compactness, termination).

## Unpack the symbols into proof obligations

Read a biconditional as two implications, not one, and distinguish a definition from a property that requires proof. For example, define “even” to mean there exists an integer k with n=2k. To show that the sum of two even integers is even, unpack witnesses i and j, then explicitly provide i+j. This makes the existential introduction and its arithmetic verification visible.

### Logical notation and what it asks of you

| Symbol | Read as | To prove it | To use it |
|---|---|---|---|
| ¬P | not P | assume P, derive a contradiction | if P also holds, anything follows |
| P ∧ Q | P and Q | prove P, then prove Q | use P, or use Q |
| P ∨ Q | P or Q | prove one of them | case split: show the goal from P and from Q |
| P → Q (also ⇒) | if P then Q | assume P, prove Q | from P obtain Q (modus ponens) |
| P ⇔ Q | P iff Q | prove P → Q and Q → P | replace one by the other |
| ∀x. P(x) | for all x | fix an *arbitrary* x, prove P(x) | instantiate at any particular term |
| ∃x. P(x) | there exists x | exhibit a witness t and prove P(t) | introduce a *fresh* name c with P(c) |
| ∃!x. P(x) | exactly one x | existence, plus P(a) ∧ P(b) → a = b | |

Also: ∈, ⊆, ∅, ∪, ∩, A \ B, A × B, ℘(A) (power set), f : A → B, and ℕ = {0, 1, 2, …} (0 included, as usual in logic). ⊢ and ⊨ are the notions of provability and truth studied in Chapters 2 and 3.

**Quantifier order matters.** ∀x. ∃y. x < y ("every number has a larger one") is true in ℕ; ∃y. ∀x. x < y ("some number exceeds all numbers, itself included") is false. In the first, y may depend on x.

**Negation rules.** ¬∀x. P ⇔ ∃x. ¬P; ¬∃x. P ⇔ ∀x. ¬P; ¬(P ∧ Q) ⇔ ¬P ∨ ¬Q; ¬(P → Q) ⇔ P ∧ ¬Q. To refute a ∀ claim you need one counterexample; to refute an ∃ claim you need a general argument.

### Proof patterns

- **Direct**: assume the hypotheses, derive the conclusion.
- **Contrapositive**: P → Q is equivalent to ¬Q → ¬P. Example: "if n² is even then n is even": if n = 2k + 1 then n² = 2(2k² + 2k) + 1 is odd.
- **Contradiction**: assume ¬Q and derive ⊥ (√2 = p/q in lowest terms forces both p and q even).
- **Cases**: split on a disjunction you know (n even or n odd) and prove the goal in each case.
- **Existence**: construct the witness (as with i + j above), or show its absence is contradictory.

## Know which structure you are reasoning about

A set ignores both order and duplication. A list preserves them. A relation on a set of nodes can contain (p,q) without containing (q,p); an equality relation cannot behave that way. A function additionally assigns each input in its domain exactly one output. Use these distinctions before deriving properties such as symmetry, injectivity, or size.

### Sets

Two sets are equal iff they have the same elements (extensionality): {1, 2, 2} = {2, 1}. To prove A = B, prove A ⊆ B and B ⊆ A. ℘(A) is the set of all subsets of A; if A has n elements, ℘(A) has 2ⁿ. A × B = {(a, b) : a ∈ A, b ∈ B}, with (a, b) = (c, d) iff a = c and b = d. Unrestricted comprehension {x : P(x)} is inconsistent (Russell: R = {x : x ∉ R} gives R ∈ R ⇔ R ∉ R); in practice one forms subsets {x ∈ A : P(x)} of a given set A.

### Relations

A binary relation R on X is a subset of X × X; write x R y for (x, y) ∈ R. Key properties:

| Property | Definition |
|---|---|
| reflexive | ∀x. x R x |
| irreflexive | ∀x. ¬(x R x) |
| symmetric | ∀x y. x R y → y R x |
| antisymmetric | ∀x y. x R y ∧ y R x → x = y |
| transitive | ∀x y z. x R y ∧ y R z → x R z |
| total (connected) | ∀x y. x R y ∨ y R x |

The **transitive closure** R⁺ is the smallest transitive relation containing R (x R⁺ y iff there is a chain x R x₁ R … R y of length ≥ 1); the **reflexive transitive closure** R* also adds x R* x. Rewriting (Chapter 4) uses these constantly: s →* t means s rewrites to t in zero or more steps.

An **equivalence relation** is reflexive, symmetric and transitive. Its **equivalence class** [x] = {y : x R y}.

**Theorem.** The classes of an equivalence relation partition X: every x lies in some class, and two classes are either equal or disjoint. Conversely every partition defines an equivalence relation ("in the same block").

*Proof.* x ∈ [x] by reflexivity. Suppose z ∈ [x] ∩ [y]. For any w ∈ [x]: x R w, and x R z gives z R x (symmetry), and y R z gives y R x (transitivity, after symmetry), so y R w (transitivity): w ∈ [y]. Hence [x] ⊆ [y], and [y] ⊆ [x] by the same argument. The converse is a direct check of the three properties. ∎

Congruence closure (Chapter 4) maintains exactly such a partition of terms.

A **partial order** ≤ is reflexive, antisymmetric and transitive; a **strict partial order** < is irreflexive and transitive (hence also asymmetric). They correspond: x < y iff x ≤ y ∧ x ≠ y. A **total (linear) order** is a partial order that is also total. Divisibility on {1, …, 8} is partial (2 and 3 are incomparable); ≤ on ℕ is total. The **lexicographic order** on pairs: (a, b) <ₗₑₓ (c, d) iff a < c, or a = c and b < d.

A relation ≻ is **well-founded** if there is no infinite descending chain x₀ ≻ x₁ ≻ x₂ ≻ …. Equivalently (using the axiom of dependent choice) every non-empty subset S has a **minimal** element: some m ∈ S with no s ∈ S such that m ≻ s. Examples: > on ℕ is well-founded; > on ℤ is not (0 > −1 > −2 > …); lexicographic order on ℕ × ℕ is well-founded, even though infinitely many pairs lie below (1, 0). Well-founded orders prove termination (Chapter 4 orders terms to show rewriting terminates). On a finite set, well-founded means acyclic.

### Functions

A function f : A → B is a relation f ⊆ A × B such that each a ∈ A has exactly one b with (a, b) ∈ f; write f(a) = b. A is the domain, B the codomain, f(A) = {f(a) : a ∈ A} the image.

- **injective** (one-to-one): f(x) = f(y) → x = y;
- **surjective** (onto): ∀b ∈ B. ∃a ∈ A. f(a) = b;
- **bijective**: both; then f has an inverse f⁻¹ : B → A.

**Facts.** The composite of injections is injective (g(f(x)) = g(f(y)) gives f(x) = f(y) gives x = y); the composite of surjections is surjective. f is injective iff it has a left inverse (for A ≠ ∅), and surjective iff it has a right inverse (this direction uses the axiom of choice for infinite sets). For finite A and B of the same size, injective ⇔ surjective (pigeonhole). Squaring mod 7 is not injective (3² ≡ 4² ≡ 2); doubling mod 7 is a bijection, inverted by multiplying by 4.

The script checks these claims on small finite examples.

```python
# Properties of finite relations, equivalence classes, closures and functions.
from itertools import product

def props(R, X):
    return {
        'reflexive':     all((x, x) in R for x in X),
        'irreflexive':   all((x, x) not in R for x in X),
        'symmetric':     all((y, x) in R for (x, y) in R),
        'antisymmetric': all(x == y for (x, y) in R if (y, x) in R),
        'transitive':    all((x, z) in R for (x, y) in R for (w, z) in R if y == w),
    }

def transitive_closure(R, X):
    T = set(R)
    for k in X:                                   # Warshall: allow k as a midpoint
        T |= {(i, j) for (i, a) in T for (b, j) in T if a == k == b}
    return T

def well_founded(R, X):
    """On a finite set: no infinite descending chain  <=>  no cycle  <=>  T has no (x, x)."""
    return all((x, x) not in transitive_closure(R, X) for x in X)

X = range(9)
cong3 = {(x, y) for x, y in product(X, X) if (x - y) % 3 == 0}
divides = {(x, y) for x, y in product(range(1, 9), repeat=2) if y % x == 0}
for name, R, D in (('mod 3', cong3, X), ('divides', divides, range(1, 9))):
    print(name + ':', ', '.join(p for p, v in props(R, D).items() if v))
classes = {frozenset(y for y in X if (x, y) in cong3) for x in X}
print('classes:', sorted(sorted(c) for c in classes))
assert all(props(cong3, X)[p] for p in ('reflexive', 'symmetric', 'transitive'))
assert all(props(divides, range(1, 9))[p] for p in ('reflexive', 'antisymmetric', 'transitive'))
assert sorted(sorted(c) for c in classes) == [[0, 3, 6], [1, 4, 7], [2, 5, 8]]

step = {(i, i + 1) for i in range(5)}             # 0 -> 1 -> ... -> 5
assert transitive_closure(step, range(6)) == {(i, j) for i in range(6) for j in range(6) if i < j}
assert well_founded(step, range(6)) and not well_founded(step | {(5, 0)}, range(6))

def injective(f):  return len(set(f.values())) == len(f)
def surjective(f, Y):  return set(f.values()) == set(Y)
sq = {x: x * x % 7 for x in range(7)}             # squaring mod 7
dbl = {x: 2 * x % 7 for x in range(7)}            # doubling mod 7
print('square mod 7:', injective(sq), surjective(sq, range(7)))
print('double mod 7:', injective(dbl), surjective(dbl, range(7)))
assert (injective(sq), injective(dbl), surjective(dbl, range(7))) == (False, True, True)
```

Expected output:

```text
mod 3: reflexive, symmetric, transitive
divides: reflexive, antisymmetric, transitive
classes: [[0, 3, 6], [1, 4, 7], [2, 5, 8]]
square mod 7: False False
double mod 7: True True
```

## Cardinality and countability

Sets A and B have the **same cardinality**, |A| = |B|, if there is a bijection A → B; |A| ≤ |B| if there is an injection A → B. A is **countable** if |A| ≤ |ℕ|, i.e. A is finite or can be listed a₀, a₁, a₂, … (possibly with repetitions).

**Schröder–Bernstein theorem.** If |A| ≤ |B| and |B| ≤ |A| then |A| = |B|. (So two injections suffice; no explicit bijection is needed.)

**Countable sets.**

- ℕ × ℕ is countable: the Cantor pairing ⟨x, y⟩ = (x + y)(x + y + 1)/2 + y is a bijection ℕ × ℕ → ℕ. It lists pairs diagonal by diagonal: all pairs with x + y = 0, then x + y = 1, and so on; ⟨x, y⟩ counts the pairs on earlier diagonals, (x + y)(x + y + 1)/2, plus the position y within the diagonal.
- ℤ and ℚ are countable (ℚ injects into ℤ × ℕ).
- A countable union of countable sets is countable (list the j-th element of the i-th set at position ⟨i, j⟩; this uses choice to fix the listings).
- The set of finite strings over a countable alphabet is countable: list by length, then alphabetically within a length (for an infinite alphabet, list strings of length ≤ n over the first n symbols at stage n). Hence **there are only countably many formulas, proofs and programs.** Gödel numbering (Chapter 7) is an explicit version of this.

**Cantor's diagonal argument.** The set of infinite 0/1 sequences is uncountable.

*Proof.* Let s₀, s₁, s₂, … be any list of sequences. Define d(n) = 1 − sₙ(n). For each k, d differs from sₖ at position k, so d is not on the list. No list contains all sequences. ∎

**Cantor's theorem.** For every set A, |A| < |℘(A)|.

*Proof.* a ↦ {a} is an injection A → ℘(A). Suppose f : A → ℘(A) were surjective. Let D = {a ∈ A : a ∉ f(a)}. Then D = f(d) for some d, and d ∈ D ⇔ d ∉ f(d) = D. Contradiction. ∎

Consequences: ℘(ℕ) and ℝ are uncountable while the set of programs is countable, so **most sets of numbers are undecidable**, before anyone exhibits a particular one. The halting problem and Tarski's theorem (Chapter 7) are the same diagonal argument applied to programs and formulas.

```python
# Countability by explicit bijections, and Cantor's diagonal argument.
from math import isqrt
from itertools import count, product

def pair(x, y):                       # Cantor pairing ℕ × ℕ → ℕ
    return (x + y) * (x + y + 1) // 2 + y

def unpair(n):
    w = (isqrt(8 * n + 1) - 1) // 2   # largest w with w(w+1)/2 <= n: the diagonal x + y
    y = n - w * (w + 1) // 2
    return w - y, y

assert all(unpair(pair(x, y)) == (x, y) for x in range(200) for y in range(200))
assert all(pair(*unpair(n)) == n for n in range(100000))
print([unpair(n) for n in range(10)])

def strings(alphabet):                 # all finite strings, shortest first
    for length in count():
        for t in product(alphabet, repeat=length):
            yield ''.join(t)
gen = strings('ab')
print([next(gen) for _ in range(10)])

# Diagonal: from any list of 0/1 sequences, build one that is not on the list.
listed = [lambda n: 0, lambda n: 1, lambda n: n % 2, lambda n: int(n > 2), lambda n: int(n == 4)]
diag = lambda n: 1 - listed[n](n)
print('diagonal sequence:', [diag(n) for n in range(5)])
assert all(diag(k) != listed[k](k) for k in range(len(listed)))
```

Expected output:

```text
[(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2), (3, 0), (2, 1), (1, 2), (0, 3)]
['', 'a', 'b', 'aa', 'ab', 'ba', 'bb', 'aaa', 'aab', 'aba']
diagonal sequence: [1, 0, 1, 0, 0]
```

## Choose induction to match the object

On a recursively constructed tree, state the desired property for each immediate subtree and combine those hypotheses at a parent. On the natural numbers, an ordinary step uses the preceding value, while strong induction makes all smaller values available. For a procedure that splits a word into unequal parts, prove each recursive argument is strictly shorter so induction on length applies even when neither part has length exactly one less.

**Worked Q&A.** Suppose R contains (a,b) and (b,c). Does it contain (a,c)? Not without transitivity or explicit membership. If R is a function graph this still does not follow; if it is a graph of reachability, concatenating the two paths does give the required evidence.

### The four forms

```text
Mathematical:  P(0)  and  ∀n. P(n) → P(n+1)                     ⟹  ∀n. P(n)
Strong:        ∀n. (∀m < n. P(m)) → P(n)                        ⟹  ∀n. P(n)
Structural:    P holds of each base object, and of each
               constructed object whenever it holds of its parts  ⟹  P holds of all objects
Well-founded:  ≻ well-founded, ∀x. (∀y. x ≻ y → P(y)) → P(x)    ⟹  ∀x. P(x)
```

All four are instances of the last. Ordinary and strong induction are well-founded induction for n ≻ m iff n = m + 1, respectively n > m; structural induction uses "is an immediate part of".

**Why well-founded induction is valid.** Suppose the premise holds but P(x) fails for some x. Then S = {x : ¬P(x)} is non-empty, so it has a minimal element m. Every y with m ≻ y is not in S, so P(y) holds; the premise then gives P(m), contradicting m ∈ S. ∎ Strong induction needs no separate base case: for n = 0 the hypothesis ∀m < 0. P(m) is vacuous, so the step must prove P(0) outright.

### Worked examples

**Worked example 1 (mathematical induction).** Claim: 1 + 3 + … + (2n − 1) = n² for all n ≥ 0.

```text
Base n = 0:  the empty sum is 0 = 0².
Step:        assume 1 + 3 + … + (2n − 1) = n².
             Then 1 + 3 + … + (2n − 1) + (2n + 1) = n² + 2n + 1 = (n + 1)².
Check:       n = 4: 1 + 3 + 5 + 7 = 16 = 4².
```

**Worked example 2 (strong induction).** Claim: every n ≥ 2 is a product of one or more primes. Assume the claim for all m with 2 ≤ m < n. If n is prime, it is a product of one prime. Otherwise n = a·b with 2 ≤ a, b < n; both are products of primes by hypothesis, and concatenating the products gives n. Exam variant with several base cases: every n ≥ 12 is 4a + 5b with a, b ≥ 0. Bases 12 = 4·3, 13 = 4·2 + 5, 14 = 4 + 2·5, 15 = 3·5; for n ≥ 16, n − 4 ≥ 12 is representable, so add one 4. (11 is not representable.)

**Worked example 3 (structural induction).** Formulas are built from atoms by ¬ and the binary connectives. Claim: atoms(φ) = binary(φ) + 1, where atoms counts atom occurrences and binary counts binary connectives.

```text
Atom p:      atoms = 1, binary = 0.                            1 = 0 + 1  ✓
¬φ:          atoms(¬φ) = atoms(φ) = binary(φ) + 1 = binary(¬φ) + 1
φ ∧ ψ:       atoms = atoms(φ) + atoms(ψ) = (binary(φ) + 1) + (binary(ψ) + 1)
                   = (binary(φ) + binary(ψ) + 1) + 1 = binary(φ ∧ ψ) + 1
Check:       (p ∧ ¬q) ∨ r has 3 atoms and 2 binary connectives.
```

**Worked example 4 (well-founded induction).** Ackermann's function

```text
A(0, n)     = n + 1
A(m+1, 0)   = A(m, 1)
A(m+1, n+1) = A(m, A(m+1, n))
```

is total. Use lexicographic order on (m, n), which is well-founded. Each right-hand side calls A only at a lexicographically smaller pair: (m, 1) < (m+1, 0); (m+1, n) < (m+1, n+1); and (m, anything) < (m+1, n+1). So if A terminates on all smaller pairs, it terminates on (m, n). Note that the inner value A(m+1, n) can be huge; only the first component matters. A grows faster than any primitive recursive function: A(3, n) = 2^(n+3) − 3.

The script checks all four examples numerically (a check, not a proof), including that every recursive call of A is at a smaller pair.

```python
# Checking the claims proved by induction in this appendix (checks, not proofs).
import math, random, sys

# Ordinary induction: 1 + 3 + ... + (2n - 1) = n^2.
assert all(sum(2 * i - 1 for i in range(1, n + 1)) == n * n for n in range(200))

# Strong induction: every n >= 2 is a product of primes (found by smallest-factor recursion).
def factor(n):
    d = next(d for d in range(2, n + 1) if n % d == 0)   # least divisor > 1 is prime
    return [n] if d == n else [d] + factor(n // d)
assert all(math.prod(factor(n)) == n for n in range(2, 2000))
print('factor(360) =', factor(360))

# Strong induction with several base cases: every n >= 12 is 4a + 5b with a, b >= 0.
assert all(any((n - 5 * b) % 4 == 0 for b in range(n // 5 + 1)) for n in range(12, 500))
assert not any((11 - 5 * b) % 4 == 0 for b in range(3))          # 11 is not

# Structural induction: in a formula built from atoms with binary connectives and ¬,
# the number of atom occurrences is the number of binary connectives plus one.
def rand_formula(d):
    r = random.random()
    if d == 0 or r < 0.2: return 'p'
    if r < 0.4: return ('¬', rand_formula(d - 1))
    return ('∧', rand_formula(d - 1), rand_formula(d - 1))
def atoms(f):   return 1 if f == 'p' else sum(atoms(g) for g in f[1:])
def binary(f):  return 0 if f == 'p' else (len(f) == 3) + sum(binary(g) for g in f[1:])
random.seed(1)
assert all(atoms(f) == binary(f) + 1 for f in (rand_formula(8) for _ in range(3000)))

# Well-founded induction: Ackermann's function terminates; each recursive call
# has a lexicographically smaller argument pair (m, n).
sys.setrecursionlimit(10000)
def ack(m, n, caller=None):
    if caller is not None:
        assert (m, n) < caller            # Python compares tuples lexicographically
    if m == 0: return n + 1
    if n == 0: return ack(m - 1, 1, (m, n))
    return ack(m - 1, ack(m, n - 1, (m, n)), (m, n))
print([[ack(m, n) for n in range(5)] for m in range(4)])
assert ack(2, 3) == 9 and ack(3, 3) == 61
```

Expected output:

```text
factor(360) = [2, 2, 2, 3, 3, 5]
[[1, 2, 3, 4, 5], [2, 3, 4, 5, 6], [3, 5, 7, 9, 11], [5, 13, 29, 61, 125]]
```

### Inductive definitions and recursion

An **inductive definition** gives base elements and rules; the defined set is the *smallest* set containing the bases and closed under the rules. Example: the set Form of propositional formulas is the smallest set containing every atom and containing ¬φ, φ ∧ ψ, φ ∨ ψ, φ → ψ, φ ⇔ ψ whenever it contains φ and ψ. Two consequences:

- **Structural induction is sound**: if P holds of the bases and is preserved by the rules, then {x : P(x)} is closed, so it contains the smallest closed set.
- **Structural recursion is well defined** provided every element is built in exactly one way (*unique readability*). Then defining f on bases and f(¬φ) from f(φ), f(φ ∧ ψ) from f(φ) and f(ψ), and so on, determines f uniquely on all formulas. Examples: the free variables of a formula, the truth value of a formula under a valuation (Chapter 2), the size of a term. Without unique readability, "f(p ∧ q ∨ r)" could be computed two ways with different answers; this is why formulas are trees (or are bracketed) and why parsing (Appendix 3) matters.

Defining a function by recursion along any well-founded relation also works (**well-founded recursion**): f(x) may use f(y) for all y with x ≻ y. Ackermann's function and functions defined by recursion on term size are examples.

## König's lemma

A **tree** has a root and each node has a set of children; a **path** (branch) starts at the root and goes from each node to one of its children. A tree is **finitely branching** if every node has finitely many children.

**König's lemma.** A finitely branching tree with infinitely many nodes has an infinite path.

*Proof.* Call a node *big* if it has infinitely many descendants. The root is big. If a node is big, its finitely many children together have infinitely many descendants, so at least one child is big (a finite union of finite sets is finite). Start at the root and repeatedly move to a big child: this never gets stuck and gives an infinite path. ∎ (Choosing a big child each time uses a weak form of choice, and "big" need not be computable.)

**Finite branching is essential.** A root with children c₁, c₂, c₃, …, where cₖ starts a chain of length k, is an infinite tree with no infinite path.

**Equivalent form.** If a finitely branching tree has no infinite path, it is finite, so there is a bound on the length of its paths. Uses in logic:

- **Compactness of propositional logic** for a countable set of atoms p₁, p₂, …: build the tree whose nodes at depth n are the valuations of p₁…pₙ that do not yet falsify any formula of the set mentioning only p₁…pₙ. If every finite subset is satisfiable, the tree has nodes at every depth, so it is infinite and binary; an infinite path is a valuation satisfying the whole set (Chapter 2).
- **Termination arguments**: if a non-deterministic procedure branches finitely and every run terminates, then there is a uniform bound on run length. This is used for tableaux (Chapter 3) and for finitely branching rewrite systems (Chapter 4).
- **Completeness proofs** (Chapter 3): a finitely branching tree of attempts to build a countermodel with no infinite path is finite, which yields a finite refutation.

## Common mistakes / exam traps

- Proving only one direction of an "iff".
- Writing "∀x ∃y" where you mean "∃y ∀x" (or reversing them when you negate).
- Using a fixed constant in place of an arbitrary element when proving a ∀ statement.
- Confusing antisymmetric with "not symmetric": = is both symmetric and antisymmetric.
- Thinking transitivity follows from having (a, b) and (b, c) in R; it must be checked for all triples.
- In Cantor's argument, forgetting that the diagonal sequence differs from the k-th listed sequence *at position k*, which is why it is not on the list.
- Treating "countable" as "finite".
- Inductive step that silently uses P(n + 1); missing base cases when the step uses P(n − 1) and P(n − 2), or several earlier values.
- Strong induction over a set that is not well-founded (e.g. all of ℤ, or ℚ⁺ under <).
- Using structural recursion on a syntax without unique readability.
- Applying König's lemma to an infinitely branching tree.

## Cheat sheet

```text
Logic         prove ∀: arbitrary x;  use ∃: fresh witness;  P⇔Q = two implications
Negation      ¬∀x.P ⇔ ∃x.¬P;   ¬∃x.P ⇔ ∀x.¬P;   ¬(P→Q) ⇔ P ∧ ¬Q
Relations     refl ∀x.xRx; sym xRy→yRx; antisym xRy∧yRx→x=y; trans xRy∧yRz→xRz
Equivalence   refl + sym + trans  ⇔  partition into classes [x]
Orders        partial: refl + antisym + trans;  strict: irrefl + trans;  total: also xRy ∨ yRx
Well-founded  no infinite ≻-chain ⇔ every non-empty set has a ≻-minimal element
Closures      R⁺ transitive closure; R* reflexive transitive closure
Functions     injective f x = f y → x = y; surjective ∀b ∃a. f a = b; bijective ⇔ invertible
Cardinality   |A| = |B| bijection;  |A| ≤ |B| injection;  Schröder–Bernstein
Countable     ℕ×ℕ: ⟨x,y⟩ = (x+y)(x+y+1)/2 + y;  ℤ, ℚ, finite strings, formulas, programs
Uncountable   0/1 sequences, ℘(ℕ), ℝ;  Cantor: |A| < |℘(A)| via D = {a : a ∉ f(a)}
Induction     ordinary, strong, structural, all = well-founded induction over some ≻
Recursion     structural recursion needs unique readability; well-founded recursion
König         finitely branching + infinite ⇒ infinite path
```

## Practice problems

**1. (Negation.)** Negate "for every ε > 0 there is N such that for all n ≥ N, |aₙ| < ε" and push ¬ inward.

**Solution.** ∃ε > 0. ∀N. ∃n ≥ N. |aₙ| ≥ ε. Each ∀ becomes ∃ and vice versa, bounded quantifiers keep their bounds (¬∀n ≥ N. P is ∃n ≥ N. ¬P), and ¬(|aₙ| < ε) is |aₙ| ≥ ε.

**2. (Relation properties.)** On ℤ, classify R = {(x, y) : x − y is even}, S = {(x, y) : x < y} and T = {(x, y) : |x − y| ≤ 1}.

**Solution.** R: reflexive (0 is even), symmetric (y − x = −(x − y)), transitive (sum of evens is even); an equivalence relation with classes "even" and "odd". S: irreflexive and transitive, hence a strict total order; not symmetric; antisymmetric vacuously (never x < y and y < x). T: reflexive and symmetric but not transitive (0 T 1 and 1 T 2, but |0 − 2| = 2).

**3. (Equivalence relations.)** Prove that if f : A → B is any function, x ~ y :⇔ f(x) = f(y) is an equivalence relation, and that its classes correspond bijectively to the image f(A).

**Solution.** Reflexive, symmetric and transitive because = is. Map [x] to f(x): well defined (x ~ y gives f(x) = f(y)), injective (f(x) = f(y) gives [x] = [y]) and onto f(A).

**4. (Injective and surjective.)** For f : ℕ → ℕ, f(n) = 2n and g : ℕ → ℕ, g(n) = ⌊n/2⌋: which are injective or surjective? Compute g ∘ f and f ∘ g.

**Solution.** f is injective (2m = 2n → m = n) but not surjective (1 is missed). g is surjective (g(2n) = n) but not injective (g(0) = g(1) = 0). g(f(n)) = ⌊2n/2⌋ = n, so g ∘ f is the identity: g is a left inverse of f, as an injection must have. f(g(n)) = 2⌊n/2⌋, which maps 3 to 2, so f ∘ g is not the identity.

**5. (Pairing.)** Compute ⟨3, 4⟩ and find (x, y) with ⟨x, y⟩ = 20.

**Solution.** ⟨3, 4⟩ = 7·8/2 + 4 = 28 + 4 = 32. For 20: the largest w with w(w + 1)/2 ≤ 20 is w = 5 (15 ≤ 20 < 21). Then y = 20 − 15 = 5 and x = w − y = 0. Check: ⟨0, 5⟩ = 5·6/2 + 5 = 20.

**6. (Diagonal argument.)** Prove that the set of all functions ℕ → ℕ is uncountable, and explain why the same proof does not show that the computable functions are uncountable.

**Solution.** Given any list f₀, f₁, …, define d(n) = fₙ(n) + 1; then d(k) ≠ fₖ(k), so d is not on the list. The computable functions are countable (each has a program), so the argument cannot apply to them as it stands. Applied to an effective list of all *total* computable functions, d would itself be total and computable, a contradiction: such a list does not exist, because totality of programs is undecidable (Chapter 7).

**7. (Strong induction.)** The sequence a₀ = 2, a₁ = 3, aₙ = 3aₙ₋₁ − 2aₙ₋₂ satisfies aₙ = 2ⁿ + 1. Prove it.

**Solution.** Bases: a₀ = 2 = 2⁰ + 1, a₁ = 3 = 2¹ + 1. Step for n ≥ 2, assuming the formula for n − 1 and n − 2: aₙ = 3(2ⁿ⁻¹ + 1) − 2(2ⁿ⁻² + 1) = 3·2ⁿ⁻¹ − 2ⁿ⁻¹ + 3 − 2 = 2·2ⁿ⁻¹ + 1 = 2ⁿ + 1. Two base cases are needed because the step uses two earlier values. Check: a₂ = 3·3 − 2·2 = 5 = 2² + 1.

**8. (Structural induction.)** Define the depth of a formula by depth(atom) = 0, depth(¬φ) = depth(φ) + 1, depth(φ ∘ ψ) = max(depth φ, depth ψ) + 1 for binary ∘. Prove that a formula of depth d has at most 2^d atom occurrences.

**Solution.** Atom: 1 = 2⁰. ¬φ: atoms(¬φ) = atoms(φ) ≤ 2^depth(φ) ≤ 2^(depth(φ)+1). φ ∘ ψ with d = max(depth φ, depth ψ) + 1: atoms = atoms(φ) + atoms(ψ) ≤ 2^(d−1) + 2^(d−1) = 2^d, since each part has depth ≤ d − 1. The bound is tight for balanced conjunctions: ((p ∧ q) ∧ (r ∧ s)) has depth 2 and 4 atoms.

**9. (Well-founded relations.)** For which of these relations ≻ is there no infinite chain x₀ ≻ x₁ ≻ x₂ ≻ …? (a) ≻ is > on ℕ; (b) ≻ is < on ℕ; (c) ≻ is ⊋ (proper superset) on finite subsets of ℕ; (d) x ≻ y means x comes after y in dictionary order on finite strings over {a, b}.

**Solution.** (a) Well-founded: a chain x₀ > x₁ > … in ℕ has at most x₀ + 1 terms. (b) Not: 0 < 1 < 2 < … is an infinite chain. (c) Well-founded: the number of elements drops at every step. (d) Not: b ≻ ab ≻ aab ≻ aaab ≻ … (compare letter by letter). Shortlex order (length first, then alphabetical) is well-founded.

**10. (König.)** A finitely branching tree has, for every n, a node at depth n. Prove it has an infinite path, and show the hypothesis "finitely branching" cannot be dropped.

**Solution.** Nodes exist at every depth, so the tree is infinite; König's lemma gives an infinite path. Without finite branching: take a root with children c₁, c₂, …, where cₖ has a single chain of descendants of total length k. There are nodes at every depth, yet every path is finite.
