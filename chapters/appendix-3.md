# Appendix 3 · Parsing and printing of formulas

The [publisher’s TOC](https://assets.cambridge.org/97805218/99574/toc/9780521899574_toc.pdf) lists no numbered subsections here. These are independent editorial practice topics, not a transcription of the appendix.

## Separate token rules from formula rules

A lexer decides how source characters group into identifiers, punctuation, and operator tokens. The parser determines how those tokens form a tree. For an invented syntax, tokenizing R(x)->S is distinct from deciding whether R takes a term argument or how tightly implication binds. Carry source spans so malformed input can be diagnosed without conflating token and grammar failures.

## Make precedence and associativity explicit

If conjunction binds more strongly than implication, p & q -> r means (p & q) -> r. If implication associates to the right, p -> q -> r means p -> (q -> r). These decisions affect meaning: with p=false, q=true, r=false, the right-associated expression is true while the left-associated one is false. Test cases where competing forms evaluate differently.

## Print for round trips, not just appearance

A printer can omit parentheses only when the surrounding context would reconstruct the same syntax tree. Give each context a binding strength and account for associativity when printing each operand. With a right-associative implication grammar, the tree Implies(Implies(p,q),r) needs parentheses around the left child. A parse-after-print test should compare trees, not necessarily exact whitespace.

## Preserve the scope of binders

A parser should implement a declared rule for how far a binder extends. The expressions (∀x. P(x)) ∨ Q(x) and ∀x. (P(x) ∨ Q(x)) do not have the same free-variable sets. A printer that moves or drops the delimiters could therefore change meaning even when every atom is displayed intact.

**Worked Q&A.** Should a formula printer be considered correct if its output resembles the source? Not by that criterion alone. Test parse(print(tree)) against the original tree, accounting for intentional normalization such as bound-name conventions if the tool uses them.
