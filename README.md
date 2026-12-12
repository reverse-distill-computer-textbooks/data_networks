# Data Networks: study guide

Original college-level study notes for **Dimitri Bertsekas and Robert Gallager, Prentice-Hall, 1987, first edition**. Start with the [reading path and labs](start.md) or the [chapter index](CHAPTERS.md).

## Edition

The [university catalog](https://opsv-fit.lib.fit.ac.jp/en/recordID/catalog.bib/BA01428710) identifies the c1987 hardcover (ISBN 9780131968257, xvi + 486 pages, LCCN 86030413). The [printed first-edition front matter](https://www.scribd.com/document/523343109/364514656-Data-Networks-by-Dimitri-Bertsekas-Robert-Gallager-PDF) and an [independent text extraction](https://www.academia.edu/4720934/DATA_NETWORKS) establish six chapters and 149 numbered entries, including four in Chapter 3’s Appendix A. Chapter 3’s other appendix is unnumbered. The guide retains the contents-list style `3.A.1`–`3.A.4`; the body uses `3A.1`–`3A.4`. The authors’ current downloadable chapter set is marked [second edition (1992)](https://faculty.engineering.asu.edu/bertsekas/books/data-networks-2nd-edition), not the edition used here. Explanations, headings, practice questions, diagram and labs are original.

## Read locally

Run `python3 -m http.server 8000` at the repo root and open [http://localhost:8000](http://localhost:8000). The HTML reader uses pinned CDN packages for Markdown and code rendering; the Markdown also works directly on GitHub. Intended [GitHub Pages URL](https://reverse-distill-computer-textbooks.github.io/data_networks/) (not deployed from this private repository).

## Run the examples

Python 3.10+ and a Rust toolchain supporting edition 2021 are sufficient. No traffic is generated; all simulations are in-memory and use standard libraries only.

```sh
python3 -m unittest discover -s tests -v
for lab in alternating_bit progressive_filling; do
  python3 "examples/python/$lab.py"
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "/tmp/$lab-test"
  "/tmp/$lab-test"
  rustc --edition=2021 "examples/rust/$lab.rs" -o "/tmp/$lab-demo"
  "/tmp/$lab-demo"
done
```

Both ports check stop-and-wait on 30,948 trace prefixes and max-min allocation on 225 exact-grid fixtures. See the tests for the assumptions behind both oracles.

The [MIT license](LICENSE) covers original material in this repository, not the textbooks or third-party libraries. This companion is not affiliated with the authors or publisher.
