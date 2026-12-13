# Appendix 3 · Parsing and printing of formulas

The [publisher’s TOC](https://assets.cambridge.org/97805218/99574/toc/9780521899574_toc.pdf) lists no numbered subsections here. These are independent editorial practice topics, not a transcription of the appendix.

## Learning goals

- Lex by longest match against an explicit operator list, keeping positions and mapping ASCII and Unicode spellings to one token.
- Parse first-order formulas by recursive descent with ¬ > ∧ > ∨ > → > ⇔, right-associative connectives, infix terms, and binders that extend as far right as possible.
- Print with only the needed parentheses, including the binder rule, and test parse(print(f)) = f and minimality.

The arithmetic version is in [Chapter 1](01.md) (§1.7–1.8). Quantifiers and free variables are developed in [Chapter 3](03.md).

## Separate token rules from formula rules

A lexer decides how source characters group into identifiers, punctuation, and operator tokens. The parser determines how those tokens form a tree. For an invented syntax, tokenizing R(x)->S is distinct from deciding whether R takes a term argument or how tightly implication binds. Carry source spans so malformed input can be diagnosed without conflating token and grammar failures.

**Tokens** in the syntax used here (an editorial design):

- identifiers (`x`, `P`, `x'`) and numerals (`42`, which are constants);
- connectives `~ ¬`, `/\ & ∧`, `\/ | ∨`, `==> →` and `<=> ⇔`, canonicalized to ¬ ∧ ∨ → ⇔;
- the keywords `forall ∀`, `exists ∃`, `true ⊤` and `false ⊥`;
- the relations `= < <= > >=`, the term operators `+ - * / ^`, and the punctuation `( ) , .`.

**Longest match.** At each position the lexer skips white space. It then reads the longest identifier or numeral, or else the longest operator *from the list* that starts there, trying longer operators first. As a result:

- `<=>` is one token, not `<=` followed by `>`;
- `--x` is `-`, `-`, `x`, because `--` is not in the list (a lexer that grouped every run of symbol characters would invent an unknown token `--`);
- `p<->q` lexes as `p < - > q`, and the *parser* rejects it.

Keywords are recognized only as whole words, so `forallx` is an identifier. Synonyms collapse to one token, so the parser has one case per connective. Every token carries its offset, which keeps lexical errors ("unexpected character '@' at 2") distinct from grammatical ones ("expected ) at end of input").

**Worked example A3.1.** Lex `x<=y<=>p==>~q`.

```text
pos 1: "<=>" fails ("<=y"), "<=" matches   → '<='       pos 4: "<=>" matches → '⇔'
pos 8: "==>" matches                       → '→'        pos 11: '~'          → '¬'
tokens: x <= y ⇔ p → ¬ q      (positions 0 1 3 4 7 8 11 12)
```

## Make precedence and associativity explicit

If conjunction binds more strongly than implication, p & q -> r means (p & q) -> r. If implication associates to the right, p -> q -> r means p -> (q -> r). These decisions affect meaning: with p=false, q=true, r=false, the right-associated expression is true while the left-associated one is false. Test cases where competing forms evaluate differently.

**Formula grammar.** Loosest binding comes first. `{…}` means repetition and `[…]` means optional.

```text
formula ::= iff
iff     ::= imp   [ "⇔" iff ]                  level 1, right-assoc
imp     ::= or    [ "→" imp ]                  level 2, right-assoc
or      ::= and   [ "∨" or  ]                  level 3, right-assoc
and     ::= unary [ "∧" and ]                  level 4, right-assoc
unary   ::= "¬" unary
          | ("∀" | "∃") ident {ident} "." formula      binder: the body is a whole formula
          | atomic
atomic  ::= "⊤" | "⊥" | "(" formula ")"
          | term rel term                      rel ∈ { = < <= > >= }, not chainable
          | ident [ "(" term {"," term} ")" ]  predicate or propositional atom
```

**Term grammar** (as in Chapter 1, with `/` added):

```text
term  ::= prod { ("+" | "-") prod }      level 1, left-assoc
prod  ::= neg  { ("*" | "/") neg }       level 2, left-assoc
neg   ::= "-" neg | power                level 3, prefix
power ::= tatom [ "^" neg ]              level 4, right-assoc
tatom ::= numeral | ident "(" [term {"," term}] ")" | ident | "(" term ")"
```

A bare identifier is a variable. A numeral is a constant `Fn("3", ())`, and a nullary function is written `c()`.

**From grammar to code.**

- A right-associative level parses its right operand by calling *the same level again*, so p → q → r becomes Imp(p, Imp(q, r)).
- A left-associative term level *loops*, so a − b − c becomes Fn(−, [Fn(−, [a, b]), c]).
- ¬ takes a `unary`, so ¬p ∧ q is And(Not p, q).
- Relations sit between terms and connectives, so ¬x + 1 = y is Not(x + 1 = y).
- Right association of the associative ∧ and ∨ only fixes which tree is built. For →, association changes the meaning.

**The "(" ambiguity.** At the start of an atomic formula, `(` may open a formula, as in `(p ∧ q) ∨ r`, or a term, as in `(x + y) < z`. The deciding token may come arbitrarily far ahead, so the parser **backtracks**:

1. Save the position.
2. Try `term rel term`.
3. On failure, restore the position and parse `"(" formula ")"`.

`((x)) = y` succeeds on the first route. `(p)` fails it, because no relation follows, and succeeds on the second. The term route never re-enters formulas, so the cost stays polynomial.

**Errors**, each reported with a position: a missing operand, a binder with no variable or no ".", `P(x,)`, `p q`, a bare term used as a formula (`x + 1`), `x = y = z`, and trailing tokens.

**Worked example A3.2.** Parse `¬∀x. P(x) → ∃y. x < y`.

```text
unary sees "¬" → unary sees "∀": binder x, ".", body = formula   (back to level 1)
    imp: left = P(x); sees "→" → imp → … unary sees "∃": binder y, body = x < y
    body = Imp(P(x), ∃y. x < y)
result: Not(Forall(x, Imp(P(x), Exists(y, x < y))))  =  ¬(∀x. (P(x) → (∃y. x < y)))
```

The ¬ covers the whole quantified implication. To get (¬∀x. P(x)) → …, write those parentheses.

## Print for round trips, not just appearance

A printer can omit parentheses only when the surrounding context would reconstruct the same syntax tree. Give each context a binding strength and account for associativity when printing each operand. With a right-associative implication grammar, the tree Implies(Implies(p,q),r) needs parentheses around the left child. A parse-after-print test should compare trees, not necessarily exact whitespace.

The precedences are ⇔ 1, → 2, ∨ 3, ∧ 4, ¬ 5 and atoms 6. show(f, ctx, tail) takes two context parameters:

- **ctx** is the least precedence allowed here. A connective node with prec < ctx is wrapped.
- **tail** is true when nothing follows f inside its group. It matters only for binders.

| Node | Child contexts | Wrapped when |
|---|---|---|
| binary connective at level p | left (p + 1, tail false); right (p, tail inherited) | p < ctx |
| ¬ | operand (5, tail inherited) | never (ctx ≤ 5) |
| ∀x. or ∃x. | body (0, tail true) | not tail |

Inside a wrap, a new group starts, with tail true. Terms follow Chapter 1: + − at 1 and * / at 2, both left-associative with contexts (p, p + 1); prefix − at 3; ^ at 4 with contexts (5, 3). Consecutive binders of the same kind merge: Forall(x, Forall(y, φ)) prints as `∀x y. φ`, which parses back to the same nested tree.

**Correctness.** parse(show(f)) = f for every supported formula. Supported means that infix symbols have their proper arity and identifiers are not keywords.

*Proof sketch* (structural induction, over every ctx and tail). Connectives are handled as in Chapter 1: each child is printed in exactly the context in which the grammar parses it. A binder printed unwrapped has tail true, so nothing follows it in its group. Its body, parsed as a whole `formula`, therefore stops at the closing parenthesis or the end of input, which is exactly where its text ends.

**Minimality.** Every emitted grouping pair is needed. A wrapped connective has too low a precedence for its position. A wrapped binder has text after it that its body would otherwise absorb. The program checks every pair on 4000 random formulas.

**Worked example A3.3.** Print Imp(And(p, Forall(x, P(x))), q).

```text
Imp (ctx 0, tail)            not wrapped
  And (ctx 3, not tail)      prec 4 ≥ 3: not wrapped
    p
    Forall (ctx 4, not tail) binder not in tail position: (∀x. P(x))
  q (ctx 2, tail)
→  p ∧ (∀x. P(x)) → q
```

Without the parentheses, `p ∧ ∀x. P(x) → q` parses as And(p, Forall(x, Imp(P(x), q))). In that tree q has moved inside the scope of x.

## Preserve the scope of binders

A parser should implement a declared rule for how far a binder extends. The expressions (∀x. P(x)) ∨ Q(x) and ∀x. (P(x) ∨ Q(x)) do not have the same free-variable sets. A printer that moves or drops the delimiters could therefore change meaning even when every atom is displayed intact.

**Rule used here:** a binder's body extends **as far right as possible**, up to an unmatched `)` or the end of input:

```text
∀x. P(x) ∧ Q(x) = ∀x. (P(x) ∧ Q(x))      p ∧ ∀x. q ∨ r = p ∧ (∀x. (q ∨ r))      ¬∃x. P(x) → q = ¬(∃x. (P(x) → q))
```

**Free variables** are defined by recursion:

```text
FV(x) = {x}      FV(f(t₁,…,tₙ)) = FV(P(t₁,…,tₙ)) = ∪ FV(tᵢ)      FV(¬φ) = FV(φ)
FV(φ ∘ ψ) = FV(φ) ∪ FV(ψ)      FV(∀x. φ) = FV(∃x. φ) = FV(φ) − {x}
```

In (∀x. P(x)) ∨ Q(x), the last x is free (FV = {x}). In ∀x. P(x) ∨ Q(x), nothing is free. The meanings differ, because only the first depends on the value of x. So a binder that is not in tail position must be wrapped. In Or(Not(Forall(x, P x)), q), the ¬ needs no wrap, but it passes "not tail" down to the binder, giving `¬(∀x. P(x)) ∨ q`. A simpler, conservative printer wraps every binder that is not at the top level. It round-trips, but it is not minimal (`p ∧ (∀x. q)`).

Renaming bound variables and capture-avoiding substitution belong to [Chapter 3](03.md). A printer must not rename variables unless the tool normalizes names on purpose, and in that case trees are compared up to renaming.

**Worked Q&A.** Should a formula printer be considered correct if its output resembles the source? Not by that criterion alone. Test parse(print(tree)) against the original tree, accounting for intentional normalization such as bound-name conventions if the tool uses them.

## Reference implementation (Python)

Self-contained; run with `python3 -I`. It prints fully bracketed trees (`full` brackets connectives and binders but shows atoms in ordinary syntax), free-variable sets, minimal printings and error messages. It then checks the round trip and minimality on random formulas.

```python
from dataclasses import dataclass
import random, re

# ---------------- abstract syntax ----------------
@dataclass(frozen=True)
class Var:    name: str
@dataclass(frozen=True)
class Fn:     name: str; args: tuple = ()
@dataclass(frozen=True)
class Top:    pass
@dataclass(frozen=True)
class Bot:    pass
@dataclass(frozen=True)
class Atom:   name: str; args: tuple = ()          # P(t1,...,tn), p, s = t
@dataclass(frozen=True)
class Not:    arg: object
@dataclass(frozen=True)
class And:    left: object; right: object
@dataclass(frozen=True)
class Or:     left: object; right: object
@dataclass(frozen=True)
class Imp:    left: object; right: object
@dataclass(frozen=True)
class Iff:    left: object; right: object
@dataclass(frozen=True)
class Forall: var: str; body: object
@dataclass(frozen=True)
class Exists: var: str; body: object

# ---------------- lexer: longest match against an explicit operator list ----------------
CANON = {"~": "¬", "/\\": "∧", "&": "∧", "\\/": "∨", "|": "∨", "==>": "→", "<=>": "⇔",
         "forall": "∀", "exists": "∃", "true": "⊤", "false": "⊥"}
SYMBOLS = sorted(["¬", "∧", "∨", "→", "⇔", "∀", "∃", "⊤", "⊥", "(", ")", ",", ".",
                  "=", "<", "<=", ">", ">=", "+", "-", "*", "/", "^",
                  "~", "/\\", "&", "\\/", "|", "==>", "<=>"], key=len, reverse=True)

WORD = re.compile(r"[A-Za-z_][A-Za-z0-9_']*|\d+")

def lex(s):                                   # -> list of (token, position)
    toks, i = [], 0
    while i < len(s):
        if s[i].isspace():
            i += 1
            continue
        m = WORD.match(s, i)
        word = m.group() if m else next((op for op in SYMBOLS if s.startswith(op, i)), None)
        if word is None:
            raise SyntaxError(f"unexpected character {s[i]!r} at {i}")
        toks.append((CANON.get(word, word), i))
        i += len(word)
    return toks

# ---------------- parser ----------------
RELS = ("=", "<", "<=", ">", ">=")
BINARY = {"⇔": (Iff, 1), "→": (Imp, 2), "∨": (Or, 3), "∧": (And, 4)}   # all right-assoc
QUANT = {"∀": Forall, "∃": Exists}
TERM_OPS = {"+": 1, "-": 1, "*": 2, "/": 2}                          # left-assoc

def is_ident(t):
    return t is not None and WORD.fullmatch(t) is not None and not t.isdigit()

class Parser:
    def __init__(self, toks):
        self.toks, self.i = toks, 0
    def peek(self):
        return self.toks[self.i][0] if self.i < len(self.toks) else None
    def fail(self, msg):
        where = self.toks[self.i][1] if self.i < len(self.toks) else "end of input"
        raise SyntaxError(f"{msg} at {where}")
    def take(self, want=None):
        t = self.peek()
        if t is None or (want is not None and t != want):
            self.fail(f"expected {want or 'a token'}")
        self.i += 1
        return t

    def formula(self, level=1):
        if level > 4:
            return self.unary()
        left = self.formula(level + 1)
        for sym, (cls, lev) in BINARY.items():
            if lev == level and self.peek() == sym:
                self.take()
                return cls(left, self.formula(level))    # same level on the right: right-assoc
        return left
    def unary(self):
        t = self.peek()
        if t == "¬":
            self.take()
            return Not(self.unary())
        if t in QUANT:
            self.take()
            names = []
            while is_ident(self.peek()):
                names.append(self.take())
            if not names:
                self.fail("bound variable expected")
            self.take(".")
            body = self.formula()                         # extends as far right as possible
            for x in reversed(names):
                body = QUANT[t](x, body)
            return body
        return self.atomic()
    def atomic(self):
        t = self.peek()
        if t in ("⊤", "⊥"):
            self.take()
            return Top() if t == "⊤" else Bot()
        if t == "(":                                      # bracketed formula, or a term?
            save = self.i
            try:
                return self.term_atom(require_relation=True)
            except SyntaxError:
                self.i = save
            self.take("(")
            f = self.formula()
            self.take(")")
            return f
        return self.term_atom(require_relation=False)
    def term_atom(self, require_relation):
        lhs = self.term()
        if self.peek() in RELS:
            return Atom(self.take(), (lhs, self.term()))
        if not require_relation:
            if isinstance(lhs, Var):
                return Atom(lhs.name)
            if isinstance(lhs, Fn) and is_ident(lhs.name):
                return Atom(lhs.name, lhs.args)
        self.fail("relation symbol expected")

    def term(self, level=1):
        if level == 3:
            if self.peek() == "-":
                self.take()
                return Fn("-", (self.term(3),))
            base = self.term_atom_()
            if self.peek() == "^":
                self.take()
                return Fn("^", (base, self.term(3)))
            return base
        left = self.term(level + 1)
        while TERM_OPS.get(self.peek()) == level:
            op = self.take()
            left = Fn(op, (left, self.term(level + 1)))   # loop: left-assoc
        return left
    def term_atom_(self):
        t = self.take()
        if t == "(":
            e = self.term()
            self.take(")")
            return e
        if t.isdigit():
            return Fn(t)
        if is_ident(t):
            if self.peek() != "(":
                return Var(t)
            self.take("(")
            args = []
            if self.peek() != ")":
                args.append(self.term())
                while self.peek() == ",":
                    self.take()
                    args.append(self.term())
            self.take(")")
            return Fn(t, tuple(args))
        self.i -= 1
        self.fail("term expected")

def parse(s):
    p = Parser(lex(s))
    f = p.formula()
    if p.peek() is not None:
        p.fail("unexpected token")
    return f

# ---------------- printer ----------------
def show_term(t, ctx=0):
    match t:
        case Var(x):
            return x
        case Fn(f, ()) if f.isdigit():
            return f
        case Fn("-", (a,)):
            s, p = "-" + show_term(a, 3), 3
        case Fn("^", (a, b)):
            s, p = f"{show_term(a, 5)} ^ {show_term(b, 3)}", 4
        case Fn(op, (a, b)) if op in TERM_OPS:
            p = TERM_OPS[op]
            s = f"{show_term(a, p)} {op} {show_term(b, p + 1)}"
        case Fn(f, args):
            return f"{f}({', '.join(show_term(a) for a in args)})"
    return f"({s})" if p < ctx else s

SYM = {Iff: ("⇔", 1), Imp: ("→", 2), Or: ("∨", 3), And: ("∧", 4)}

def show(f, ctx=0, tail=True):
    """ctx: least precedence allowed here; tail: nothing follows f inside its group."""
    match f:
        case Top():
            return "⊤"
        case Bot():
            return "⊥"
        case Atom(r, (a, b)) if r in RELS:
            return f"{show_term(a)} {r} {show_term(b)}"
        case Atom(r, ()):
            return r
        case Atom(r, args):
            return f"{r}({', '.join(show_term(a) for a in args)})"
        case Forall() | Exists():
            q, names, body = ("∀" if isinstance(f, Forall) else "∃"), [], f
            while type(body) is type(f):
                names.append(body.var)
                body = body.body
            s = f"{q}{' '.join(names)}. {show(body)}"
            return s if tail else f"({s})"            # a binder swallows everything to its right
        case Not(a):
            prec = 5
            wrap = prec < ctx
            s = "¬" + show(a, 5, tail or wrap)
        case _:
            sym, prec = SYM[type(f)]
            wrap = prec < ctx
            s = f"{show(f.left, prec + 1, False)} {sym} {show(f.right, prec, tail or wrap)}"
    return f"({s})" if wrap else s

# ---------------- free variables and a fully bracketed view ----------------
def fv_term(t):
    return {t.name} if isinstance(t, Var) else set().union(*map(fv_term, t.args))

def fv(f):
    match f:
        case Atom(_, args):        return set().union(*map(fv_term, args))
        case Not(a):               return fv(a)
        case Forall(x, b) | Exists(x, b): return fv(b) - {x}
        case Top() | Bot():        return set()
    return fv(f.left) | fv(f.right)

def full(f):
    match f:
        case Not(a):               return "¬" + full(a)
        case Forall(x, b):         return f"(∀{x}. {full(b)})"
        case Exists(x, b):         return f"(∃{x}. {full(b)})"
        case And() | Or() | Imp() | Iff():
            return f"({full(f.left)} {SYM[type(f)][0]} {full(f.right)})"
    return show(f)

# ---------------- demonstrations ----------------
print(lex("x<=y<=>p==>~q"))
for s in ["p /\\ q \\/ r ==> s <=> t", "p /\\ forall x. q \\/ r", "~forall x. P(x) ==> exists y. x < y"]:
    print(f"{s:36} {full(parse(s))}")
for s in ["(forall x. P(x)) \\/ Q(x)", "forall x. P(x) \\/ Q(x)"]:
    print(f"{s:36} FV = {sorted(fv(parse(s)))}")
P = lambda v: Atom("P", (Var(v),))
print(show(Or(Not(Forall("x", P("x"))), Atom("q"))), "|",
      show(Imp(And(Atom("p"), Forall("x", P("x"))), Atom("q"))), "|",
      show(Forall("x", Forall("y", Atom("<", (Var("x"), Fn("^", (Fn("-", (Var("y"),)), Fn("2")))))))))
for bad in ["p /\\", "forall x p", "P(x,)", "p q", "x + 1", "x = y = z", "p<->q"]:
    try:
        parse(bad)
        print("ACCEPTED", bad)
    except SyntaxError as e:
        print(f"{bad!r:12} {e}")

# ---------------- round-trip and minimality tests on random formulas ----------------
rng = random.Random(5)
def rterm(d):
    if d == 0 or rng.random() < 0.3:
        return rng.choice([Var("x"), Var("y"), Fn("0"), Fn("c")])
    k = rng.choice(["+", "-", "*", "/", "^", "neg", "f"])
    if k == "neg": return Fn("-", (rterm(d - 1),))
    return Fn(k, (rterm(d - 1), rterm(d - 1)))
def rform(d):
    if d == 0 or rng.random() < 0.2:
        return rng.choice([Atom("p"), Top(), Atom("P", (rterm(2),)), Atom(rng.choice(RELS), (rterm(2), rterm(2)))])
    k = rng.choice([Not, And, Or, Imp, Iff, Forall, Exists])
    if k is Not: return Not(rform(d - 1))
    if k in (Forall, Exists): return k(rng.choice("xyz"), rform(d - 1))
    return k(rform(d - 1), rform(d - 1))
def parses_to(toks, f):
    try:
        p = Parser(toks)
        return p.formula() == f and p.peek() is None
    except SyntaxError:
        return False
pairs = 0
for _ in range(4000):
    f = rform(5)
    toks = lex(show(f))
    assert parses_to(toks, f), show(f)                       # parse(show(f)) == f
    stack = []
    for i, (t, _) in enumerate(toks):                        # drop each grouping pair
        if t == "(":
            stack.append((i, i > 0 and is_ident(toks[i - 1][0])))   # f( ... ) is a call
        elif t == ")":
            j, call = stack.pop()
            if not call:
                pairs += 1
                assert not parses_to(toks[:j] + toks[j + 1:i] + toks[i + 1:], f), show(f)
print(f"4000 random formulas round-trip; all {pairs} grouping parenthesis pairs are needed")
```

```text
[('x', 0), ('<=', 1), ('y', 3), ('⇔', 4), ('p', 7), ('→', 8), ('¬', 11), ('q', 12)]
p /\ q \/ r ==> s <=> t              ((((p ∧ q) ∨ r) → s) ⇔ t)
p /\ forall x. q \/ r                (p ∧ (∀x. (q ∨ r)))
~forall x. P(x) ==> exists y. x < y  ¬(∀x. (P(x) → (∃y. x < y)))
(forall x. P(x)) \/ Q(x)             FV = ['x']
forall x. P(x) \/ Q(x)               FV = []
¬(∀x. P(x)) ∨ q | p ∧ (∀x. P(x)) → q | ∀x y. x < (-y) ^ 2
'p /\\'      expected a token at end of input
'forall x p' expected . at end of input
'P(x,)'      term expected at 4
'p q'        unexpected token at 2
'x + 1'      relation symbol expected at end of input
'x = y = z'  unexpected token at 6
'p<->q'      term expected at 3
4000 random formulas round-trip; all 13654 grouping parenthesis pairs are needed
```

## Common mistakes / exam traps

- Matching `<=` before `<=>`, or grouping every run of symbol characters, which invents tokens such as `--`.
- Recognizing a keyword by prefix, so that `forallx` is read as `forall x`.
- Making → left-associative. (p → q) → r and p → (q → r) differ at p = 0, q = 1, r = 0.
- Forgetting that ¬p ∧ q is (¬p) ∧ q, whereas ¬∀x. φ ∧ ψ is ¬(∀x. (φ ∧ ψ)).
- Ending a binder's body at the first connective.
- Printing (∀x. P(x)) ∧ Q unwrapped, or forgetting that "not tail" passes through ¬.
- Committing to the formula route at `(`, so that `(x + y) < z` fails to parse.
- Accepting `x + 1` as a formula, or accepting `x = y = z`.
- Comparing strings, or comparing up to logical equivalence, in round-trip tests. Compare trees.

## Cheat sheet

```text
lex: skip space; longest identifier/numeral, else longest listed operator; keep positions; canonicalize synonyms
formulas: ⇔ 1, → 2, ∨ 3, ∧ 4, ¬ 5, atoms 6; binary connectives right-assoc; binder body = whole formula (extends right)
atom: term rel term | P(t,…) | p | ⊤ | ⊥;  at "(": try term rel term, else backtrack to "(" formula ")"
terms: + - (1, left), * / (2, left), prefix - (3), ^ (4, right)
right-assoc: (p+1, p) via same-level call; left-assoc: loop, (p, p+1)
printer: wrap connective iff prec < ctx; wrap binder iff not tail; tail false for left operands,
         inherited by right operands and ¬, true inside a wrap; ∀x.∀y. prints as ∀x y.
FV(∀x.φ) = FV(φ) − {x};   tests: parse(show f) = f, and every printed grouping pair is needed
```

## Practice problems

**Problem 1.** Fully bracket `¬p ∧ q → r ∨ s ⇔ t`.

**Solution.** Group from the tightest operator outwards: ¬p, then ¬p ∧ q, then r ∨ s, then →, then ⇔. The result is (((¬p ∧ q) → (r ∨ s)) ⇔ t), which is what the program's `full` prints.

**Problem 2.** Lex `p<->q`, and say where and why the parse fails.

**Solution.** At position 1, neither `<=>` nor `<=` matches, so the lexer takes `<`. The tokens are p < - > q. The parser reads p, the relation `<`, and a prefix `-` whose operand must be a term atom. `>` is not one, so the error is "term expected at 3". To support `<->`, add it to the list and map it to ⇔.

**Problem 3.** Parse `∀x. P(x) → ∃y. Q(x, y) ∧ R(y)` and give its free variables. Repeat for `(∀x. P(x)) → ∃y. Q(x, y) ∧ R(y)`.

**Solution.** The first is ∀x. (P(x) → ∃y. (Q(x, y) ∧ R(y))), with FV = ∅. The second is (∀x. P(x)) → ∃y. (Q(x, y) ∧ R(y)). Its x in Q(x, y) lies outside the scope of ∀x, so FV = {x}. Both were checked with `fv`.

**Problem 4.** Print with minimal parentheses: (a) And(Exists(x, P x), Exists(y, Q y)); (b) Not(Imp(p, Forall(x, q))); (c) Iff(Forall(x, p), q) and Iff(q, Forall(x, p)).

**Solution.**

- (a) `(∃x. P(x)) ∧ ∃y. Q(y)`: only the right binder is in tail position.
- (b) `¬(p → ∀x. q)`: → is level 2 under ¬ (ctx 5), so it is wrapped. Inside the wrap, the binder is in tail position.
- (c) `(∀x. p) ⇔ q` and `q ⇔ ∀x. p`.

All of these were produced by `show` and parse back to their trees.

**Problem 5.** Print the terms (a) Fn(−, [Fn(−, [a, b]), Fn(−, [c])]); (b) Fn(−, [a, Fn(−, [b, c])]); (c) Fn(^, [Fn(^, [a, b]), c]); (d) Fn(−, [Fn(^, [a, b])]).

**Solution.**

- (a) `a - b - -c`. The prefix minus has prec 3 ≥ 2, and the lexer splits `- -`.
- (b) `a - (b - c)`.
- (c) `(a ^ b) ^ c`.
- (d) `-a ^ b`, which means −(a^b). By contrast, (−a)^b prints as `(-a) ^ b`.

**Problem 6.** Give inputs starting with `(` that need, respectively, the term route, the formula route, and a term route through nested parentheses. Why is fixed lookahead not enough?

**Solution.**

- `(x + y) < z` takes the term route.
- `(p ∧ q) ∨ r` takes the formula route: the term attempt fails at ∧, and the parser backtracks.
- `((x)) = y` takes the term route through two levels.

The deciding token (`<`, `∧` or `=`) follows a bracketed prefix of any length.

**Problem 7.** Prove that a binder printed in a non-tail position needs its parentheses.

**Solution.** If the binder is not in tail position, some text T follows it in the same group, and T starts with an ancestor's binary connective. Without the parentheses, the parser reads the binder's body as a whole `formula`, which continues through T until an unmatched `)` or the end. So the ancestor's right operand would move inside the binder's scope. The result is a different tree, possibly with different free variables, as in (∀x. P(x)) ∧ Q(x).

**Problem 8.** Make ∧ left-associative. What changes? Print And(And(p, q), r) and And(p, And(q, r)) under both conventions.

**Solution.** The `and` level becomes the loop `unary { "∧" unary }`, and the printer contexts for ∧ become (4, 5).

| Tree | Right-assoc ∧ (here) | Left-assoc ∧ |
|---|---|---|
| And(And(p, q), r) | `(p ∧ q) ∧ r` | `p ∧ q ∧ r` |
| And(p, And(q, r)) | `p ∧ q ∧ r` | `p ∧ (q ∧ r)` |

The meanings agree but the trees do not, so the parser and the printer must use the same convention.
