# Appendix 2 · OCaml made light of

The [publisher’s preview](https://www.cambridge.org/core/books/abs/handbook-of-practical-logic-and-automated-reasoning/ocaml-made-light-of/FC280DB283986B8162B149036ED33C7A) frames this appendix as an introduction to the book’s largely functional programming environment. The headings below are editorial.

## Learning goals

- Read OCaml-style code: expressions, `let … in`, curried functions, recursion, variants and `match`.
- Use lists with map, filter and the two folds, including the book's `itlist` style, and predict the results by hand.
- Handle failure with exceptions (`failwith`, `try … with`) or options, and know when each is appropriate.
- Use finite partial functions (immutable maps) as the book's code does for valuations, substitutions and environments.
- Translate each idiom into runnable Python and know where Python differs: late-binding closures, no tail-call optimization, no exhaustiveness check.

OCaml is not installed here, so every OCaml code block below is **unchecked** pseudocode in OCaml style. Each Python code block is a complete program that runs under `python3 -I` and prints its checks. The book's code uses this style from [Chapter 1](01.md) onwards, and [Appendix 3](appendix-3.md) is a larger worked example.

## Treat computation as producing a value

In OCaml, a binding typically gives a name to a value; computing a revised expression does not require mutating the old one. This is a good fit for a proof search that tries multiple branches: each branch can extend the old state with a different assumption. If a mutable structure is used for performance, document exactly which branches share it.

**Expressions and values.** Every OCaml phrase is an expression with a type and, when evaluated, a value. Basic types include `int`, `bool`, `string`, `unit` (whose only value is `()`), tuples `int * string`, lists `int list` and functions `int -> bool`. `if c then a else b` is an expression whose branches must have the same type. Evaluation is **eager** (call by value): arguments are evaluated before the function body runs. The *order* in which arguments are evaluated is unspecified, so do not rely on side effects inside arguments.

**`let`.** `let x = e` binds a name at the top level. `let x = e1 in e2` binds x in e2 only. A later `let x = …` *shadows* the earlier x; it does not change it. Anything defined earlier that mentioned x still sees the old value. This is **lexical scoping** of immutable bindings.

```ocaml
(* unchecked *)
let x = 1 in
let f y = x + y in        (* f captures the value of x, which is 1 *)
let x = 10 in             (* a new x; the old one is unchanged *)
f 5                       (* = 6 *)
```

**Type inference.** OCaml infers types without annotations. `fun x -> x` gets the **polymorphic** type `'a -> 'a`, where `'a` stands for any type. **Equality** `=` is structural (it compares trees); `==` compares physical identity. Proof code uses `=`.

```python
# Python closures capture *variables*, not values ("late binding"):
x = 1
f = lambda y: x + y
x = 10
print("late binding:", f(5))                      # 15, not 6

def make_adder(x):                                # a new scope freezes x: OCaml's behaviour
    return lambda y: x + y
x = 1
g = make_adder(x)
x = 10
print("own scope:", g(5))                         # 6

# Immutable updates: build a new value, keep the old one (useful for backtracking)
state0 = frozenset({"p"})
branch1, branch2 = state0 | {"q"}, state0 | {"¬q"}
print(sorted(state0), sorted(branch1), sorted(branch2))
```

```text
late binding: 15
own scope: 6
['p'] ['p', 'q'] ['p', '¬q']
```

**Worked example A2.1 (evaluation by substitution).** Evaluate `let sq x = x * x in let y = sq 3 in sq (y + 1)`.

1. Evaluate `sq 3`: substitute x := 3 in `x * x`, giving 9. So y = 9.
2. Evaluate the argument first (call by value): y + 1 = 10.
3. Then sq 10 = 100.

Purely functional code can always be understood this way, by replacing names with their values. That property is what makes recursive definitions easy to prove correct by induction ([Appendix 1](appendix-1.md)).

## Functions, currying and recursion

**Functions are values.** `fun x -> e` is an anonymous function. `let f x y = e` abbreviates `let f = fun x -> fun y -> e`. That is **currying**: a two-argument function is a function that returns a function. Two conventions follow:

- **Application associates to the left:** `f x y` means `(f x) y`.
- **Arrow types associate to the right:** `int -> int -> int` means `int -> (int -> int)`.

So `f 3` is a legitimate value, a **partial application**. A function taking a tuple, `let g (x, y) = …`, has type `int * int -> int` and cannot be partially applied.

**Higher-order functions** take or return functions. `let twice f x = f (f x)` has type `('a -> 'a) -> 'a -> 'a`. **Composition** is `fun x -> f (g x)`.

**Recursion** needs `let rec`. A call is a **tail call** if it is the last thing the function does. OCaml runs tail calls in constant stack space, so an accumulator-passing loop can handle long lists. Python never eliminates tail calls, and its default recursion limit is about 1000, so Python versions of deep recursions should use loops.

```ocaml
(* unchecked *)
let add x y = x + y                 (* add : int -> int -> int *)
let inc = add 1                     (* partial application: int -> int *)
let twice f x = f (f x)             (* ('a -> 'a) -> 'a -> 'a *)
let rec sum = function [] -> 0 | h :: t -> h + sum t              (* stack depth n *)
let sum_acc l = let rec go acc = function [] -> acc | h :: t -> go (acc + h) t in go 0 l
```

```python
from functools import partial

add = lambda x: lambda y: x + y          # curried
inc = add(1)                             # partial application
twice = lambda f: lambda x: f(f(x))
print(inc(41), twice(inc)(5), twice(twice(inc))(0))

def mul(x, y): return x * y              # uncurried; partial() fixes the leading arguments
print(partial(mul, 3)(7))

def sum_rec(l):                          # mirrors the non-tail-recursive OCaml sum
    return 0 if not l else l[0] + sum_rec(l[1:])
def sum_acc(l):                          # the accumulator version, written as a loop
    acc = 0
    for h in l:
        acc += h
    return acc
print(sum_rec([1, 2, 3, 4]), sum_acc(range(100000)))
try:
    sum_rec(list(range(5000)))
except RecursionError:
    print("sum_rec on 5000 elements: RecursionError (Python has no tail-call elimination)")
```

```text
42 7 4
21
10 4999950000
sum_rec on 5000 elements: RecursionError (Python has no tail-call elimination)
```

**Why the accumulator version is correct.** Claim: go acc l = acc + sum l. The proof is by induction on l.

- Base case: go acc [] = acc = acc + 0.
- Step: go acc (h :: t) = go (acc + h) t = (acc + h) + sum t, by the induction hypothesis, and that equals acc + (h + sum t) = acc + sum (h :: t).

Taking acc = 0 gives sum_acc l = sum l. The generalization to an arbitrary acc is what makes the induction go through.

## Model alternatives with constructors

A small formula type can distinguish an atom from an implication using constructors. Pattern matching then dispatches directly on the case instead of parsing the printed representation again. A recursive visitor should explicitly cover every constructor and visit every child that matters. A catch-all branch can conceal missing support when a new formula form is added.

**Algebraic data types** (variants). A type is a list of alternatives. Each alternative has a constructor, possibly carrying data, and a type may be recursive or polymorphic:

```ocaml
(* unchecked *)
type 'a option = None | Some of 'a                     (* built in *)
type 'a list = [] | (::) of 'a * 'a list               (* built in; [1;2] = 1 :: 2 :: [] *)
type prop = Atom of string | Not of prop | And of prop * prop | Or of prop * prop

let rec eval v = function
  | Atom a -> v a
  | Not p -> not (eval v p)
  | And (p, q) -> eval v p && eval v q
  | Or (p, q) -> eval v p || eval v q
```

**Pattern matching** tries the cases from top to bottom. A pattern may be:

- a constructor applied to sub-patterns;
- a variable, which binds;
- `_`, which matches anything without binding;
- a constant;
- a tuple or a list pattern such as `h :: t`;
- an alternative `p | q`.

It may also carry a guard, `when cond`. The compiler **warns about non-exhaustive matches** and unused cases. That is the main safety benefit, and a catch-all `_ ->` switches it off. Python's `match` gives no such warning: an unmatched value falls through, and a function then returns `None`.

```python
from dataclasses import dataclass

@dataclass(frozen=True)
class Atom: name: str
@dataclass(frozen=True)
class Not:  arg: object
@dataclass(frozen=True)
class And:  left: object; right: object
@dataclass(frozen=True)
class Or:   left: object; right: object
@dataclass(frozen=True)
class Imp:  left: object; right: object      # added later: watch what breaks

def evaluate(v, p):
    match p:
        case Atom(a):   return v[a]
        case Not(q):    return not evaluate(v, q)
        case And(q, r): return evaluate(v, q) and evaluate(v, r)
        case Or(q, r):  return evaluate(v, q) or evaluate(v, r)
        case _:         raise TypeError(f"unhandled constructor {type(p).__name__}")

def atoms(p):                                 # set of atom names, by structural recursion
    match p:
        case Atom(a):  return {a}
        case Not(q):   return atoms(q)
        case _:        return atoms(p.left) | atoms(p.right)   # silently covers Imp too

f = Or(And(Atom("p"), Not(Atom("q"))), Atom("r"))
print(evaluate({"p": True, "q": False, "r": False}, f), sorted(atoms(f)))
g = Imp(Atom("p"), Atom("s"))
print(sorted(atoms(g)))                       # works by luck: Imp has left/right fields
try:
    evaluate({"p": True, "s": False}, g)
except TypeError as e:
    print("evaluate:", e)                     # explicit failure beats a silent None
```

```text
True ['p', 'q', 'r']
['p', 's']
evaluate: unhandled constructor Imp
```

The catch-all in `atoms` happened to work for the new constructor. The catch-all in `evaluate` would have silently returned a wrong answer if it had returned a default instead of raising.

## Lists and the standard higher-order functions

OCaml lists are immutable, singly linked sequences. `h :: t` (cons) is O(1), while `l1 @ l2` (append) costs O(length l1). The standard combinators, with their types:

```text
map       : ('a -> 'b) -> 'a list -> 'b list           map f [x1;…;xn]  = [f x1; …; f xn]
filter    : ('a -> bool) -> 'a list -> 'a list
fold_left : ('b -> 'a -> 'b) -> 'b -> 'a list -> 'b     fold_left f b [x1;…;xn] = f (… (f (f b x1) x2) …) xn
fold_right: ('a -> 'b -> 'b) -> 'a list -> 'b -> 'b     fold_right f [x1;…;xn] b = f x1 (f x2 (… (f xn b)))
exists, for_all : ('a -> bool) -> 'a list -> bool
```

The book's own library is written in the same spirit. `itlist f l b` is a fold from the right, with the argument order of `fold_right`, and `end_itlist f l` folds a non-empty list without a starting value:

```text
itlist f [x1; …; xn] b   =  f x1 (f x2 (… (f xn b)))
end_itlist f [x1; …; xn] =  f x1 (f x2 (… (f xn-1 xn)))      fails on []
```

Sets are commonly represented as **sorted lists without duplicates**, so that union and intersection are linear merges and structural equality coincides with set equality.

**Which fold?** For an associative operation with a unit, as in sum or union, both folds give the same answer. For subtraction they do not:

```text
fold_left  (-) 10 [1;2;3] = ((10 − 1) − 2) − 3 = 4
fold_right (-) [1;2;3] 10 = 1 − (2 − (3 − 10)) = 1 − (2 − (−7)) = 1 − 9 = −8
```

fold_left is tail-recursive. fold_right needs stack depth proportional to the list length, but it preserves order naturally: `fold_right (fun x acc -> x :: acc) l []` copies l, whereas the fold_left version reverses it.

```python
from functools import reduce

def itlist(f, l, b):                       # f x1 (f x2 (... (f xn b)))
    for x in reversed(l):
        b = f(x, b)
    return b

def end_itlist(f, l):
    if not l:
        raise ValueError("end_itlist: empty list")
    b = l[-1]
    for x in reversed(l[:-1]):
        b = f(x, b)
    return b

def fold_left(f, b, l):
    return reduce(f, l, b)

def setify(l):                             # canonical set: sorted, no duplicates
    return sorted(set(l))

def union(s, t):                           # linear merge of two canonical sets
    out, i, j = [], 0, 0
    while i < len(s) and j < len(t):
        if s[i] == t[j]: out.append(s[i]); i += 1; j += 1
        elif s[i] < t[j]: out.append(s[i]); i += 1
        else: out.append(t[j]); j += 1
    return out + s[i:] + t[j:]

sub = lambda a, b: a - b
print(fold_left(sub, 10, [1, 2, 3]), itlist(sub, [1, 2, 3], 10))         # 4, -8
print(itlist(lambda x, acc: [x] + acc, [1, 2, 3], []),                     # copy
      fold_left(lambda acc, x: [x] + acc, [], [1, 2, 3]))                  # reverse
print(end_itlist(lambda x, y: f"({x} ∧ {y})", ["p", "q", "r"]))
print(list(map(lambda x: x * x, [1, 2, 3])), [x for x in range(10) if x % 3 == 0])
print(setify([3, 1, 3, 2]), union([1, 3, 5], [2, 3, 6]))
print(any(x > 2 for x in [1, 3]), all(x > 2 for x in [1, 3]))
print([(x, y) for x in [1, 2] for y in "ab"])                               # allpairs-style
```

```text
4 -8
[1, 2, 3] [3, 2, 1]
(p ∧ (q ∧ r))
[1, 4, 9] [0, 3, 6, 9]
[1, 2, 3] [1, 2, 3, 5, 6]
True False
[(1, 'a'), (1, 'b'), (2, 'a'), (2, 'b')]
```

**Worked example A2.2 (tracing itlist).** Compute itlist (fun x acc -> x * x + acc) [1; 2; 3] 0.

```text
itlist f [1;2;3] 0 = f 1 (itlist f [2;3] 0)
                   = f 1 (f 2 (itlist f [3] 0))
                   = f 1 (f 2 (f 3 0))
                   = f 1 (f 2 9) = f 1 13 = 14
```

Check: 1 + 4 + 9 = 14. ✓

## Options and exceptions

There are two ways to express "this may have no answer".

- **Option:** return `None` or `Some v`, and force the caller to match. Use it when absence is an ordinary outcome.
- **Exception:** `failwith "msg"` raises `Failure "msg"`, and `try e with Failure _ -> e'` handles it. Use it when failure should propagate through several calls to a handler far away. The book's code uses exceptions heavily for search, for example "try each candidate until one does not fail".

```ocaml
(* unchecked *)
let rec tryfind f = function
  | [] -> failwith "tryfind"
  | h :: t -> (try f h with Failure _ -> tryfind f t)
let can f x = try ignore (f x); true with Failure _ -> false
let rec assoc_opt k = function [] -> None | (a, b) :: t -> if a = k then Some b else assoc_opt k t
```

Two classic traps. First, a handler `with _ ->` also catches exceptions you did not mean to handle, such as `Not_found` or `Stack_overflow` (and in Python, `KeyboardInterrupt` if you write a bare `except:`). Catch the specific exception. Second, in Python, `None` is also an ordinary value, so `d.get(k)` cannot distinguish "absent" from "present with value None".

```python
class Failure(Exception):
    pass

def failwith(msg):
    raise Failure(msg)

def tryfind(f, l):                      # first successful f(x); fails if all fail
    for x in l:
        try:
            return f(x)
        except Failure:
            pass
    failwith("tryfind")

def can(f, x):
    try:
        f(x)
        return True
    except Failure:
        return False

def big(x):
    return x * 10 if x > 2 else failwith("too small")

print(tryfind(big, [1, 2, 3, 4]), can(big, 1), can(big, 5))
try:
    tryfind(big, [0, 1])
except Failure as e:
    print("Failure:", e)

def assoc_opt(k, pairs):                # option style: None means "absent"
    return next((b for a, b in pairs if a == k), None)
print(assoc_opt(2, [(1, "a"), (2, "b")]), assoc_opt(9, [(1, "a")]))
```

```text
30 False True
Failure: tryfind
b None
```

## Finite partial functions

Logic code constantly needs maps from finitely many keys to values: valuations (atom ↦ bool), substitutions (variable ↦ term), and union-find parent links. The book's library provides an immutable map type for this, with operations along the following lines. The notation (x ↦ y) f means "f, updated at x".

```text
undefined          the everywhere-undefined function
(x |-> y) f        f updated so that x maps to y (other keys unchanged; f itself unchanged)
(x |=> y)          (x |-> y) undefined, a one-point function
apply f x          f(x), failing if x is not in the domain
tryapplyd f x d    f(x) if defined, else the default d
defined f x        whether x is in the domain
undefine x f       f with x removed;   dom f, ran f, graph f   domain, range, list of pairs
```

The essential property is **persistence**. An update returns a new map and leaves the old one valid. A search that tries "x ↦ true" in one branch and "x ↦ false" in another can share the old map, and nothing needs to be undone on backtracking. Efficient implementations share structure using balanced or Patricia trees, so an update costs O(log n), not a copy of the whole map. The Python model below copies a dict, which is O(n) per update but has the same meaning.

```python
from types import MappingProxyType as frozen

class Failure(Exception):
    pass

undefined = frozen({})

def update(x, y, f):                     # (x |-> y) f
    g = dict(f); g[x] = y
    return frozen(g)

def single(x, y):                        # (x |=> y)
    return update(x, y, undefined)

def apply(f, x):
    if x not in f:
        raise Failure("apply")
    return f[x]

def tryapplyd(f, x, d):
    return f.get(x, d)

def undefine(x, f):
    return frozen({k: v for k, v in f.items() if k != x})

v0 = update("p", True, single("q", False))      # (p |-> true) ((q |=> false))
v1 = update("q", True, v0)                       # a branch that overrides q
print(dict(v0), dict(v1))                        # v0 is unchanged
print(apply(v1, "q"), tryapplyd(v0, "r", None), "r" in v0, sorted(undefine("p", v1)))
try:
    apply(v0, "r")
except Failure as e:
    print("apply failed:", e)
try:
    v0["p"] = False
except TypeError:
    print("read-only: updates must go through update()")
```

```text
{'q': False, 'p': True} {'q': True, 'p': True}
True None False ['q']
apply failed: apply
read-only: updates must go through update()
```

**Worked example A2.3.** Let f = (1 ↦ "a") ((2 ↦ "b") undefined) and g = (2 ↦ "c") f.

- In g, apply g 2 = "c", because the newest binding for a key wins.
- apply f 2 = "b" still, because f was not mutated.
- tryapplyd g 3 "none" = "none".
- dom g = {1, 2}.
- undefine 1 g has domain {2}.

## Keep a simple executable reference

A pure recursive definition often mirrors the intended mathematical recurrence and makes a good reference even if a faster version changes traversal or uses an accumulator. The following original sketch counts leaves; its branches expose the argument that the whole count is a sum of child counts.

```ocaml
type form = Atom of string | Implies of form * form

let rec atoms = function
  | Atom _ -> 1
  | Implies (left, right) -> atoms left + atoms right
```

**Worked Q&A.** How many atoms are in Implies(Atom "p", Implies(Atom "p", Atom "r"))? Three occurrences. The function does not count distinct names; use a set-valued recurrence if that is the intended question.

**Three versions side by side** (the OCaml sketch above is unchecked; the Python below runs):

```ocaml
(* unchecked *)
let rec atoms_acc t k = match t with            (* accumulator: atoms_acc t k = atoms t + k *)
  | Atom _ -> k + 1
  | Implies (l, r) -> atoms_acc l (atoms_acc r k)
let rec names = function                        (* distinct names, as a set *)
  | Atom a -> [a]
  | Implies (l, r) -> union (names l) (names r)
```

```python
from dataclasses import dataclass

@dataclass(frozen=True)
class Atom:    name: str
@dataclass(frozen=True)
class Implies: left: object; right: object

def atoms(t):                            # the reference definition
    match t:
        case Atom(_):        return 1
        case Implies(l, r):  return atoms(l) + atoms(r)

def atoms_acc(t, k=0):                   # accumulator version
    match t:
        case Atom(_):        return k + 1
        case Implies(l, r):  return atoms_acc(l, atoms_acc(r, k))

def names(t):                            # distinct names
    match t:
        case Atom(a):        return {a}
        case Implies(l, r):  return names(l) | names(r)

t = Implies(Atom("p"), Implies(Atom("p"), Atom("r")))
print(atoms(t), atoms_acc(t), sorted(names(t)))

import random
rng = random.Random(0)
def rand(d):
    return Atom(rng.choice("pqr")) if d == 0 or rng.random() < 0.3 else Implies(rand(d - 1), rand(d - 1))
assert all(atoms_acc(s, k) == atoms(s) + k for s in (rand(8) for _ in range(500)) for k in (0, 7))
print("atoms_acc agrees with the reference on 500 random trees")
```

```text
3 3 ['p', 'r']
atoms_acc agrees with the reference on 500 random trees
```

**Proof that atoms_acc t k = atoms t + k** (structural induction on t, for all k at once):

- Atom: atoms_acc (Atom a) k = k + 1 = atoms (Atom a) + k.
- Implies(l, r): atoms_acc l (atoms_acc r k) = atoms_acc l (atoms r + k), by the hypothesis for r. That equals atoms l + (atoms r + k), by the hypothesis for l with accumulator atoms r + k. And that is atoms (Implies(l, r)) + k.

The hypothesis is needed "for every k", because the recursive call on l uses a different accumulator. The random test is a sanity check, not a proof.

## Common mistakes / exam traps

- Reading `f x y` as f applied to the pair (x, y). It is (f x) y. Likewise `a -> b -> c` is a -> (b -> c).
- Expecting a later `let x = …` to change what an earlier function sees. OCaml binds values lexically. Python closures, by contrast, see the variable's *current* value (late binding).
- Mixing up fold_left and fold_right (or itlist) for a non-associative operation. With (−): fold_left gives 4 and fold_right gives −8 on the example above.
- Building a list with fold_left and cons, then being surprised that it comes out reversed.
- Putting `_ ->` first, so it shadows later cases. A catch-all also hides a missing case when a constructor is added.
- Catching every exception (`with _ ->`, or a bare `except:`), which swallows real errors.
- Using `None` as both "absent" and a legitimate value.
- Mutating a shared map during backtracking search instead of using persistent updates.
- Deep recursion in Python: there is no tail-call elimination, and the recursion limit is about 1000.
- Using `==` (physical equality) where `=` (structural equality) is meant.

## Cheat sheet

```text
let x = e in body      lexical, immutable; later lets shadow, never mutate
fun x -> e ; let f x y = e  ≡  let f = fun x -> fun y -> e  (curried)
f x y = (f x) y        a -> b -> c = a -> (b -> c)       partial application: f x
let rec ; tail call = last action, constant stack in OCaml (not in Python)
type t = A | B of int | C of t * t ;  match e with p1 -> e1 | p2 when g -> e2 | _ -> e3
'a option = None | Some of 'a ;  failwith "m" raises Failure "m" ;  try e with Failure _ -> e'
map, filter, exists, for_all;  fold_left f b [x1..xn] = f(..f(f b x1) x2..) xn
itlist f [x1..xn] b = f x1 (f x2 (.. (f xn b)))   end_itlist: same, no seed, fails on []
sets = sorted duplicate-free lists; union/intersect = linear merge
finite partial functions: undefined, (x |-> y) f, (x |=> y), apply, tryapplyd, defined; persistent
Python: dataclass(frozen) + match ≈ variants; lambdas/partial ≈ currying; closures late-bind
```

## Practice problems

**Problem 1.** Give the most general types of (a) `fun f x -> f (f x)`; (b) `fun x y -> x`; (c) `fun f g x -> f (g x)`; (d) `itlist`.

**Solution.**

- (a) `('a -> 'a) -> 'a -> 'a`. f's result is fed back into f, so its argument and result types agree.
- (b) `'a -> 'b -> 'a`.
- (c) `('b -> 'c) -> ('a -> 'b) -> 'a -> 'c`, which is composition.
- (d) `('a -> 'b -> 'b) -> 'a list -> 'b -> 'b`. The function combines an element with the accumulated result.

**Problem 2.** Evaluate `let x = 2 in let f y = x * y in let x = 5 in f x`. What does the literal Python transcription print, and why?

**Solution.** In OCaml, f captured x = 2, and the final call is f 5, because the argument x is the new 5. The result is 2·5 = 10. In Python, `x = 2; f = lambda y: x * y; x = 5; print(f(x))` prints 25, because the closure reads the variable x when it is called, and x is now 5. Wrapping the lambda in a function that takes x as a parameter restores OCaml's behaviour.

**Problem 3.** Compute fold_left (fun acc x -> 2 * acc + x) 0 [1; 0; 1; 1] and itlist (fun x acc -> x + 2 * acc) [1; 0; 1; 1] 0. Interpret each result.

**Solution.**

- fold_left: 0 → 1 → 2 → 5 → 11. This reads the list as the binary numeral 1011 (most significant bit first), which is 11.
- itlist works from the right: f 1 0 = 1, then f 1 1 = 3, then f 0 3 = 6, then f 1 6 = 13. This reads 1101 (least significant bit first), which is 13.

Both were checked with the Python `fold_left` and `itlist` above.

**Problem 4.** Define `length` and `rev` using itlist. What is the cost of rev?

**Solution.** length l = itlist (fun _ n -> n + 1) l 0. rev l = itlist (fun x acc -> acc @ [x]) l []. Each append costs O(length acc), so rev costs O(n²) in total. The accumulator version, fold_left (fun acc x -> x :: acc) [] l, costs O(n).

**Problem 5.** Using `tryfind` and `can` from the exceptions block, evaluate tryfind (fun x -> if x * x > 10 then x else failwith "no") [1; 2; 3; 4; 5] and can (tryfind f) [1; 2], where f is the same function.

**Solution.** The candidates fail for 1, 2 and 3 (their squares 1, 4 and 9 are ≤ 10), and 4 succeeds, so the result is 4. Later elements are never tried. For [1; 2] every candidate fails, tryfind raises Failure, and `can` returns false.

**Problem 6.** Let v = (p ↦ true) ((q ↦ false) undefined) and w = (q ↦ true) v. Give apply v q, apply w q, tryapplyd v r false and dom w. Why does the book prefer persistent maps for valuations in DPLL-style search?

**Solution.** apply v q = false, apply w q = true, tryapplyd v r false = false, and dom w = {p, q}. With persistence, each branch extends its parent's valuation without destroying it. Backtracking is then just returning to the old map, and there is no undo log to get wrong. ([Chapter 2](02.md) uses DPLL.)

**Problem 7.** Write a pattern-matching function that counts the connectives in a `prop` (Atom, Not, And, Or). Explain what the OCaml compiler says if the `Or` case is forgotten, and what Python does.

**Solution.** In OCaml: `let rec conns = function Atom _ -> 0 | Not p -> 1 + conns p | And (p, q) | Or (p, q) -> 1 + conns p + conns q`. If Or were missing, the compiler would warn that the match is not exhaustive and give an example of an unmatched value (an `Or`). At run time the program would raise `Match_failure`. In Python the match simply falls through and the function returns `None`, and the arithmetic `1 + None` raises a TypeError somewhere else, far from the cause.

**Problem 8.** Prove that sum_acc l = sum l, where go acc [] = acc and go acc (h :: t) = go (acc + h) t, and sum_acc l = go 0 l. Explain why a direct induction on "go 0 l = sum l" gets stuck.

**Solution.** Prove the stronger claim go acc l = acc + sum l for all acc, by induction on l (the full argument is in the recursion section). Taking acc = 0 then gives the result. A direct induction gets stuck because the step case asks about go h t (accumulator h), while the induction hypothesis covers only go 0 t. Generalizing the accumulator, the same move as in the atoms_acc proof, is the standard fix.
