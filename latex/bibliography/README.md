# Bibliography for The Computational Cosmos

This directory contains the shared bibliography for all 12 documents in The Computational Cosmos series.

## Files

- **cosmos-master.bib** - Master BibTeX file containing all references used across the series

## Citation Guidelines

### Key Naming Convention

Use the format `AuthorYear` or `AuthorAuthorYear` for consistency:

- Single author: `Borcherds1992`
- Two authors: `ConwayNorton1979`
- Three+ authors: `FrenkelLepowskyMeurman1988` or use first author + "etal": `Duncanetal2007`
- Organizations: `CODATA2018`, `ATLAS1985`

### Entry Types

Common entry types used:

- `@article` - Journal articles
- `@book` - Books and monographs
- `@inproceedings` - Conference proceedings
- `@phdthesis` - PhD dissertations
- `@misc` - Preprints, arXiv papers, web resources

### Categories

References are organized into categories (marked with comments in the .bib file):

1. **Foundational Works** - Conway & Norton, ATLAS, Borcherds
2. **Triality and Spin Groups** - Cartan, Adams
3. **Exceptional Groups and E₈** - Humphreys, Dynkin
4. **Pariah Groups** - Janko, Norton, O'Nan, Rudvalis, Lyons
5. **Moonshine and VOA** - Duncan, Gannon, vertex operator algebras
6. **Holography and AdS/CFT** - Maldacena, holographic principle
7. **Physical Constants** - CODATA, Feynman, fine structure constant
8. **Category Theory** - Mac Lane, Lurie, 2-categories
9. **Octonions and Division Algebras** - Baez, Huerta
10. **Computational Theory** - Church, Turing, lambda calculus
11. **Leech Lattice** - Leech, Conway, sphere packing

### Using biblatex Categories

You can assign entries to categories in the .bib file:

```bibtex
@article{ConwayNorton1979,
  ...
  keywords = {moonshine, atlas}
}
```

Then filter by category in your document:

```latex
\printbibliography[keyword=moonshine, title={Moonshine References}]
```

## Adding New References

When adding new references from the 28 DOCX files:

1. **Check for duplicates** - Search the existing .bib file first
2. **Use consistent keys** - Follow the `AuthorYear` convention
3. **Include DOI/arXiv** - Add `doi` or `eprint` fields when available
4. **Add to appropriate category** - Use the category comments in the file
5. **Complete metadata** - Include volume, number, pages, publisher, ISBN/ISSN

### Example Entry

```bibtex
@article{Duncan2007,
  author = {Duncan, John F. R.},
  title = {Super-moonshine for Conway's largest sporadic group},
  journal = {Duke Mathematical Journal},
  volume = {139},
  number = {2},
  pages = {255--315},
  year = {2007},
  doi = {10.1215/S0012-7094-07-13922-X},
  keywords = {moonshine, sporadic, conway}
}
```

## References from DOCX Files

As content is migrated from the 28 DOCX files in `context/docx/`, extract all cited works and add them to `cosmos-master.bib`. Priority references to extract:

- **Atlas framework** papers
- **Triality** and D₄ papers
- **Pariah moonshine** papers (Duncan, Cheng, etc.)
- **Holographic structures** and CFT papers
- **Fine structure constant** derivations
- **Hexality** and S₆ papers
- **PT-symmetric** quantum mechanics papers
- **Spider relator** and group presentation papers

## Building Documents with Bibliography

The bibliography is loaded automatically in each document's `main.tex`:

```latex
\addbibresource{../bibliography/cosmos-master.bib}
```

Citations are inserted using:

```latex
\cite{ConwayNorton1979}
\cite[Theorem 3.2]{Borcherds1992}
```

The bibliography is printed at the end of each document:

```latex
\printbibliography
```

## Bibliography Style

We use the **alphabetic** style with **biber** backend:

- Citations appear as [CN79], [Bor92], etc.
- Sorted by author, then year, then title
- Maximum 99 authors shown (maxbibnames=99)
- Author initials only (giveninits=true)
- DOI, URL, and arXiv links included

## Compilation

The bibliography is processed by `biber` (not `bibtex`). The build process is:

```bash
pdflatex main.tex
biber main
pdflatex main.tex
pdflatex main.tex
```

This is handled automatically by `latexmk` in the Makefile.

## Maintenance

- **Regular cleanup**: Remove unused entries periodically
- **Consistency checks**: Ensure all entries follow conventions
- **Cross-reference**: Verify citations match bibliography entries
- **Update**: Add new references as the field evolves

## Questions?

For questions about bibliography management, see:
- BibLaTeX documentation: https://ctan.org/pkg/biblatex
- Biber documentation: https://ctan.org/pkg/biber
