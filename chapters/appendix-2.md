# Appendix 2 · OCaml made light of

The [publisher’s preview](https://www.cambridge.org/core/books/abs/handbook-of-practical-logic-and-automated-reasoning/ocaml-made-light-of/FC280DB283986B8162B149036ED33C7A) frames this appendix as an introduction to the book’s largely functional programming environment. The headings below are editorial.

## Treat computation as producing a value

In OCaml, a binding typically gives a name to a value; computing a revised expression does not require mutating the old one. This is a good fit for a proof search that tries multiple branches: each branch can extend the old state with a different assumption. If a mutable structure is used for performance, document exactly which branches share it.

## Model alternatives with constructors

A small formula type can distinguish an atom from an implication using constructors. Pattern matching then dispatches directly on the case instead of parsing the printed representation again. A recursive visitor should explicitly cover every constructor and visit every child that matters. A catch-all branch can conceal missing support when a new formula form is added.

## Keep a simple executable reference

A pure recursive definition often mirrors the intended mathematical recurrence and makes a good reference even if a faster version changes traversal or uses an accumulator. The following original sketch counts leaves; its branches expose the argument that the whole count is a sum of child counts.

```ocaml
type form = Atom of string | Implies of form * form

let rec atoms = function
  | Atom _ -> 1
  | Implies (left, right) -> atoms left + atoms right
```

**Worked Q&A.** How many atoms are in Implies(Atom "p", Implies(Atom "p", Atom "r"))? Three occurrences. The function does not count distinct names; use a set-valued recurrence if that is the intended question.
