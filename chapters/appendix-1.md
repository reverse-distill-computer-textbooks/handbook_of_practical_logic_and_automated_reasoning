# Appendix 1 · Mathematical background

The [publisher’s overview](https://www.cambridge.org/core/books/abs/handbook-of-practical-logic-and-automated-reasoning/mathematical-background/52D934802B55B9C3934D0E596473C2CD) describes this appendix as a reference. The headings below are editorial study aids.

## Unpack the symbols into proof obligations

Read a biconditional as two implications, not one, and distinguish a definition from a property that requires proof. For example, define “even” to mean there exists an integer k with n=2k. To show that the sum of two even integers is even, unpack witnesses i and j, then explicitly provide i+j. This makes the existential introduction and its arithmetic verification visible.

## Know which structure you are reasoning about

A set ignores both order and duplication. A list preserves them. A relation on a set of nodes can contain (p,q) without containing (q,p); an equality relation cannot behave that way. A function additionally assigns each input in its domain exactly one output. Use these distinctions before deriving properties such as symmetry, injectivity, or size.

## Choose induction to match the object

On a recursively constructed tree, state the desired property for each immediate subtree and combine those hypotheses at a parent. On the natural numbers, an ordinary step uses the preceding value, while strong induction makes all smaller values available. For a procedure that splits a word into unequal parts, prove each recursive argument is strictly shorter so induction on length applies even when neither part has length exactly one less.

**Worked Q&A.** Suppose R contains (a,b) and (b,c). Does it contain (a,c)? Not without transitivity or explicit membership. If R is a function graph this still does not follow; if it is a graph of reachability, concatenating the two paths does give the required evidence.
