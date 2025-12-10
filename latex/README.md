# The Computational Cosmos - LaTeX Documentation

This directory contains the complete LaTeX infrastructure for **The Computational Cosmos**, a 12-document series defining cosmic computation from first principles through exceptional mathematics.

## Overview

The Computational Cosmos is formalized as a pure model of computation analogous to lambda calculus, but grounded in exceptional mathematics. Where lambda calculus defines computation through abstraction and application, the Computational Cosmos defines computation through **resonance, conservation, and categorical structure** emerging from the Triality Envelope.

## Document Series

The series consists of 12 self-contained but interconnected documents organized in three tiers:

### Tier I: Foundations (Documents 1-4)
1. **The Primitives** - The irreducible elements of cosmic computation
2. **The Boundary** - The 12,288-cell toroidal complex
3. **The Resonance System** - 96-valued logic and conservation
4. **The Triality Envelope** - The 2-categorical source of exceptional mathematics

### Tier II: Semantics (Documents 5-8)
5. **Computation as Morphism** - The categorical semantics of cosmic computation
6. **Truth and Conservation** - The logical foundations of cosmic computation
7. **The Operators L, R, κ** - The adjoint structure of cosmic computation
8. **The Category of Substrates** - Atlas as initial object

### Tier III: Architecture (Documents 9-12)
9. **The Holographic Structure** - Bulk-boundary duality in the Computational Cosmos
10. **PT-Chiral Duality** - Enantiomorphic structure and pariah partition
11. **The Seven Modalities** - Fundamental aspects of computational being
12. **Physical Constants from Exceptional Mathematics** - The fine structure constant and beyond

## Directory Structure

```
text/
├── shared/                      # Shared LaTeX infrastructure
│   ├── cosmos.cls              # Custom document class
│   ├── cosmos-math.sty         # Mathematical macros (~150 commands)
│   ├── cosmos-theorems.sty     # Theorem environments
│   ├── cosmos-symbols.sty      # Custom symbols
│   ├── cosmos-xref.sty         # Cross-reference system
│   └── cosmos-biblatex.sty     # Bibliography configuration
│
├── bibliography/
│   ├── cosmos-master.bib       # Master bibliography
│   └── README.md               # Citation guidelines
│
├── doc01-primitives/           # Document 1
│   ├── main.tex                # Entry point
│   ├── metadata.tex            # Title, author, abstract
│   └── sections/               # Content sections
│
├── doc02-boundary/ ... doc12-constants/
│   [Same structure for all documents]
│
├── build/                       # Build output (PDFs)
├── .latexmkrc                  # latexmk configuration
├── Makefile                    # Build orchestration
└── README.md                   # This file
```

## Quick Start

### Building All Documents

```bash
cd text/
make all
```

This compiles all 12 documents in dependency order and places PDFs in `build/`.

### Building by Tier

```bash
make tier1    # Build Tier I: Foundations (docs 1-4)
make tier2    # Build Tier II: Semantics (docs 5-8)
make tier3    # Build Tier III: Architecture (docs 9-12)
```

### Building Individual Documents

```bash
make build/doc01-primitives.pdf
make build/doc05-computation.pdf
make build/doc12-constants.pdf
```

### Watch Mode (Continuous Compilation)

```bash
make watch                       # Watch all documents
make watch-doc01-primitives      # Watch specific document
```

### Cleaning

```bash
make clean      # Remove auxiliary files (keep PDFs)
make cleanall   # Remove all generated files including PDFs
```

## Prerequisites

### Required LaTeX Packages

The documents require a modern LaTeX distribution (TeX Live 2020+ or MikTeX) with:

- **Core**: amsmath, amsthm, amssymb, mathtools
- **Cross-references**: xr-hyper, hyperref, cleveref
- **Bibliography**: biblatex (with biber backend)
- **Graphics**: tikz, tikz-cd
- **Tables**: booktabs, array
- **Utilities**: geometry, fancyhdr, enumitem, mdframed, thmtools

### Build Tools

- **latexmk** - Automated LaTeX compilation
- **biber** - Bibliography processing for biblatex
- **make** - Build orchestration

### Installation

**Ubuntu/Debian:**
```bash
sudo apt-get install texlive-full latexmk biber
```

**macOS (with Homebrew):**
```bash
brew install --cask mactex
# latexmk and biber included in MacTeX
```

**Windows:**
- Install MikTeX or TeX Live
- Ensure `latexmk` and `biber` are included or install separately

## Cross-Document Referencing

Each document is **standalone** (can be read independently) but **self-referential** (references earlier documents).

### Label Naming Convention

Labels follow the format: `prefix-type:descriptor`

**Prefixes by document:**
```
doc01: prim-    (primitives)
doc02: bnd-     (boundary)
doc03: res-     (resonance)
doc04: tri-     (triality)
doc05: comp-    (computation)
doc06: cons-    (conservation)
doc07: op-      (operators)
doc08: sub-     (substrates)
doc09: holo-    (holographic)
doc10: pt-      (PT-chiral)
doc11: mod-     (modalities)
doc12: phys-    (physical constants)
```

**Types:**
```
def:     definitions
thm:     theorems
prop:    propositions
lem:     lemmas
cor:     corollaries
eq:      equations
fig:     figures
tab:     tables
sec:     sections
```

### Creating Labels

**Within the same document:**
```latex
\begin{definition}\label{prim-def:cell}
  A \textbf{Cell} is...
\end{definition}

See \cref{prim-def:cell} for the definition.
```

**Referencing another document:**
```latex
% In doc03-resonance:
Recall the definition of a Cell from \xrefdef{prim}{def:cell}.

The Boundary (\xrefsec{bnd}{sec:torus}) contains exactly \BoundarySize cells.
```

### Cross-Reference Commands

```latex
\xrefthm{prim}{main-theorem}      % Reference theorem
\xrefdef{bnd}{toroidal-lattice}   % Reference definition
\xrefeq{res}{mirror-formula}      % Reference equation
\xreffig{tri}{envelope-diagram}   % Reference figure
\xreftab{comp}{morphism-table}    % Reference table
\xrefsec{cons}{gauge-fibration}   % Reference section
\xref{holo}{key-result}           % Generic reference
```

The cross-reference system automatically:
- Loads prerequisite documents using `xr-hyper`
- Creates working hyperlinks in PDFs
- Provides intelligent reference names via `cleveref`

## Mathematical Macros

The `cosmos-math.sty` package provides ~150 custom macros for consistent notation:

### Groups and Algebras
```latex
\Monster              % Monster group 𝕄
\EightE              % E₈
\Griess              % Griess algebra 𝔊
\JayOne, \JayThree   % Janko groups J₁, J₃
```

### Categories
```latex
\Atlas               % Atlas category
\Prog                % Program category
\TrialityEnv         % Triality Envelope 𝒯
```

### Operators
```latex
\embed    % π (embedding)
\lift     % λ (lifting)
\crush    % κ (crush)
\mirror   % mirror function
```

### Constants
```latex
\BoundarySize        % 12,288
\OrbitCount          % 513
\GriessSize          % 196,884
\ConservationPeriod  % 768
```

### Formulas
```latex
\HolographicFormula    % 196,884 = 16 × 12,288 + 276
\OrbitFormula          % 513 = 27 × 19
\FineStructure         % α⁻¹ = 137.035999...
```

See `shared/cosmos-math.sty` for the complete list.

## Theorem Environments

### Available Environments

**Plain style:**
```latex
\begin{theorem}...\end{theorem}
\begin{proposition}...\end{proposition}
\begin{lemma}...\end{lemma}
\begin{corollary}...\end{corollary}
```

**Definition style:**
```latex
\begin{definition}...\end{definition}
\begin{axiom}...\end{axiom}
\begin{construction}...\end{construction}
```

**Remark style:**
```latex
\begin{remark}...\end{remark}
\begin{example}...\end{example}
\begin{notation}...\end{notation}
```

**Special:**
```latex
\begin{principle}...\end{principle}
\begin{conjecture}...\end{conjecture}
\begin{question}...\end{question}
```

### Highlighted Environments

For key results, use boxed environments:

```latex
\begin{maintheorem}[Triality Uniqueness]
  D₄ is the unique simple Lie algebra with S₃ outer automorphism.
\end{maintheorem}

\begin{keydefinition}[Cell]
  A Cell is the fundamental computational unit...
\end{keydefinition}

\begin{masterequation}
  196{,}884 = 16 \times 12{,}288 + 276
\end{masterequation}
```

### Numbering

All theorem-like environments share a counter within each section:
- Theorem 2.3
- Definition 2.4
- Lemma 2.5

This makes cross-references clear and sequential.

## Adding Content

### Workflow for New Content

1. **Identify target document** - Based on outline.md and DOCX sources
2. **Choose section** - Pick appropriate section file in `docNN-name/sections/`
3. **Add content** - Write LaTeX content with proper labels
4. **Use macros** - Employ shared macros from `cosmos-math.sty`
5. **Cross-reference** - Link to definitions/theorems from earlier documents
6. **Build** - Compile to verify formatting and references
7. **Update bibliography** - Add citations to `cosmos-master.bib`

### Example: Adding a Theorem to Document 4

**File:** `doc04-triality/sections/02-first-principle.tex`

```latex
\subsection{The Uniqueness of D₄}

\begin{maintheorem}[Triality Uniqueness]
\label{tri-thm:uniqueness}
Among all simple Lie algebras, $\DynkinD{4}$ is the unique algebra possessing an outer automorphism group isomorphic to $S_3$.
\end{maintheorem}

\begin{proof}
The proof proceeds by examining the Dynkin diagrams of all simple Lie algebras...
[Proof content]
\end{proof}

This result relies on the definition of triality indices from \xrefdef{prim}{triality-index}.
```

## Compilation Notes

### Build Order

Documents **must** be compiled in order (doc01 before doc02, etc.) due to cross-references. The Makefile handles this automatically:

```make
build/doc02-boundary.pdf: build/doc01-primitives.pdf
build/doc03-resonance.pdf: build/doc02-boundary.pdf
# ...and so on
```

### Compilation Steps

For each document, the build process is:

1. `pdflatex main.tex` - First pass
2. `biber main` - Process bibliography
3. `pdflatex main.tex` - Second pass (resolve references)
4. `pdflatex main.tex` - Third pass (finalize)

This is automated by `latexmk`.

### Common Issues

**Issue:** `Package xr Error: No file ../doc01-primitives/main.aux`
**Solution:** Compile doc01 first: `make build/doc01-primitives.pdf`

**Issue:** Bibliography entries missing
**Solution:** Ensure `cosmos-master.bib` contains the entries and run biber

**Issue:** Cross-references show `??`
**Solution:** Compile multiple times (latexmk does this automatically)

## Contributing

### Adding Sections

To add a new section to a document:

1. Create `sections/NN-sectionname.tex`
2. Add `\input{sections/NN-sectionname}` to `main.tex`
3. Write content with appropriate labels
4. Build document to verify

### Modifying Shared Infrastructure

**Important:** Changes to `shared/*.sty` or `shared/cosmos.cls` affect **all** documents. Test thoroughly:

```bash
make cleanall
make tier1    # Test with first tier
```

### Adding Macros

To add a new mathematical macro:

1. Edit `shared/cosmos-math.sty`
2. Add macro with descriptive name
3. Document in comments
4. Test in a document
5. Rebuild all documents: `make cleanall && make all`

## Migration from DOCX

Content from the 28 DOCX files in `context/docx/` should be migrated systematically:

1. **Read DOCX file** - Extract mathematical content
2. **Map to document** - Identify target document (1-12) and section
3. **Convert formulas** - Transform Word equations to LaTeX
4. **Add labels** - Apply naming conventions
5. **Extract references** - Add to `cosmos-master.bib`
6. **Create cross-references** - Link to earlier documents
7. **Build and verify** - Compile and check output

See `../outline.md` for the mapping of DOCX files to document sections.

## Help

### Build Targets

```bash
make help      # Show all available targets
make list      # List all 12 documents
```

### Documentation

- **LaTeX guide**: [Overleaf Learn](https://www.overleaf.com/learn)
- **BibLaTeX**: [CTAN Documentation](https://ctan.org/pkg/biblatex)
- **Cross-references**: See `shared/cosmos-xref.sty` comments
- **Macros**: See `shared/cosmos-math.sty` for complete list

### Troubleshooting

- Check `.log` files in `build/` for errors
- Ensure all required packages are installed
- Verify file paths are correct
- Rebuild from scratch: `make cleanall && make all`

## License

Copyright © 2025 The Computational Cosmos Team, UOR Foundation Research Series

---

**The Computational Cosmos** - Defining computation from first principles through exceptional mathematics.
