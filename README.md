# Handbook of Practical Logic and Automated Reasoning: study guide

Independent companion to John Harrison’s 2009 Cambridge University Press volume (ISBN 9780521899574). Seven chapters, all 75 numbered sections, and three appendices follow the [publisher’s contents](https://assets.cambridge.org/97805218/99574/toc/9780521899574_toc.pdf). Labels within chapters are editorial. The guide does not reproduce the book’s prose, diagrams, examples, or exercises.

## Read

Run `python3 -m http.server 8000 --bind 127.0.0.1` and open [the local reader](http://127.0.0.1:8000/). Its chapter index, within-chapter navigation, full-text search, and language previews follow [the manifest](chapters.json). JavaScript libraries for rendering, sanitization, and highlighting load from version-pinned CDNs. Or read [the Markdown introduction](start.md).

## Run the lab

```sh
python3 -m unittest discover -s tests -v
python3 examples/closure.py
rustc --edition=2021 --test examples/closure.rs -o /tmp/closure-tests
/tmp/closure-tests
rustc --edition=2021 examples/closure.rs -o /tmp/closure-demo
/tmp/closure-demo
ocaml examples/closure.ml
```

All three programs test 16 equation subsets, distinct function arities, and a case requiring a second signature scan. They agree that equating two input names makes the two paired outputs equal, while equal normalization results do not force equal inputs. The OCaml file was checked with OCaml 5.3.0 and runs its checks before printing its demo.

The [MIT license](LICENSE) applies to the companion’s original material only.
