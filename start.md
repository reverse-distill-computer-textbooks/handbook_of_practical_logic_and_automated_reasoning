# Start here

John Harrison’s *Handbook of Practical Logic and Automated Reasoning* (Cambridge, 2009) asks how to turn a logical method into a program and how to tell when that program is justified. Start with the question the program answers, not the acronym of the solver.

## Choose the question first

- **Can two small circuits disagree?** Encode the disagreement in propositional logic. A satisfying assignment is a witness; unsatisfiability rules out that kind of mismatch.
- **Does equality propagate through pure function symbols?** Use congruence. An equality of argument tuples entails equality of the corresponding applications, but do not assume a function is injective.
- **Do I need an actual proof?** A decision procedure may report a result; a proof-producing procedure must also supply a derivation that an independent checker can accept.
- **Will a procedure always finish?** Read the fragment and its hypotheses. First-order proof search and decision procedures do not offer the same guarantee.

The [publisher’s contents](https://assets.cambridge.org/97805218/99574/toc/9780521899574_toc.pdf) fixes the 2009 chapter and section order. Section labels in this companion are editorial; the examples and practice questions are independent.

## Lab: congruence closure

Suppose a telemetry model has two source names, `north` and `south`, and a pure `normalize` operation. An explicit equality `north = south` makes the two normalized terms equal. A two-argument `pair` built from the original and normalized names then also agrees. If you assert *only* equality of the normalized outputs, nothing forces the names themselves to be equal. A function could use the same normalization code for both sources.

![Forward propagation from equal sources to equal normalized values and equal pairs.](assets/congruence.svg)

- [Python model](examples/closure.py)
- [Rust model](examples/closure.rs)
- [OCaml model](examples/closure.ml)

Each round hashes the function symbol and the current classes of the arguments. Matching signatures cause a merge. An earlier key can become stale after a later merge, so repeat until a full pass makes no merge. Each successful merge costs one class and the finite table bounds that count. This deliberately simple implementation does not explain its merges with proof certificates or handle quantifiers, interpreted arithmetic, or disequality constraints. See [equality and rewriting](chapters/04.md) to compare the assumptions.
