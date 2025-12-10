%%
%% cosmos.cls - Document class for The Computational Cosmos series
%% Based on amsbook for mathematical monograph typesetting
%%

\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{../shared/cosmos}[2025/12/06 v1.0 The Computational Cosmos document class]

%% Base class - amsbook for mathematical content
\LoadClass[11pt,oneside]{amsbook}

%% ========================================
%% Core Mathematical Packages
%% ========================================

\RequirePackage{amsmath}        % AMS mathematical typesetting
\RequirePackage{amsthm}         % AMS theorem environments
\RequirePackage{amssymb}        % AMS mathematical symbols
\RequirePackage{mathtools}      % Enhanced amsmath features

%% ========================================
%% Cross-Reference Packages
%% ========================================

\RequirePackage{xr-hyper}       % Cross-document references with hyperlinks
\RequirePackage{hyperref}       % PDF hyperlinks and metadata
\RequirePackage{cleveref}       % Intelligent cross-references

%% Hyperref configuration
\hypersetup{
  colorlinks=true,
  linkcolor=blue,
  citecolor=blue,
  urlcolor=blue,
  bookmarksdepth=3,
  bookmarksopen=true,
  pdfstartview={FitH}
}

%% ========================================
%% Typography and Layout Packages
%% ========================================

\RequirePackage{enumerate}      % Enhanced enumeration environments
\RequirePackage{enumitem}       % Customizable lists
\RequirePackage{booktabs}       % Professional table formatting
\RequirePackage{array}          % Enhanced array and tabular

%% ========================================
%% Graphics and Diagrams
%% ========================================

\RequirePackage{graphicx}       % Include graphics
\RequirePackage{tikz}           % Drawing and diagrams
\RequirePackage{tikz-cd}        % Commutative diagrams
\RequirePackage[all]{xy}        % XY-pic diagrams (for \xymatrix)
\usetikzlibrary{arrows,calc,patterns,decorations.pathmorphing}

%% ========================================
%% Index
%% ========================================

\RequirePackage{imakeidx}       % Index generation
\makeindex[columns=2, title=Index, intoc]

%% ========================================
%% Bibliography
%% ========================================

\RequirePackage[
  backend=biber,
  style=alphabetic,
  sorting=nyt,
  maxbibnames=99,
  giveninits=true,
  doi=true,
  url=true,
  eprint=true
]{biblatex}

%% ========================================
%% Document Metadata Commands
%% ========================================

\newcommand{\@docnumber}{0}
\newcommand{\@doctitle}{}
\newcommand{\@docsubtitle}{}
\newcommand{\@docabstract}{}
\newcommand{\@dockeywords}{}

\newcommand{\docnumber}[1]{%
  \renewcommand{\@docnumber}{#1}%
  \SetDocNumber{#1}%
  \LoadExternalDocs%
}
\newcommand{\doctitle}[1]{\renewcommand{\@doctitle}{#1}}
\newcommand{\docsubtitle}[1]{\renewcommand{\@docsubtitle}{#1}}
\newcommand{\docabstract}[1]{\renewcommand{\@docabstract}{#1}}
\newcommand{\dockeywords}[1]{\renewcommand{\@dockeywords}{#1}}

%% ========================================
%% Series Branding
%% ========================================

\newcommand{\seriesname}{The Computational Cosmos}
\newcommand{\seriesaffiliation}{UOR Foundation Research Series}
\newcommand{\seriesdocument}[1]{Document #1 of 12}

%% ========================================
%% Page Layout
%% ========================================

\RequirePackage{geometry}
\geometry{
  letterpaper,
  margin=1.25in,
  top=1.5in,
  bottom=1.5in
}

%% ========================================
%% Headers and Footers
%% ========================================

\RequirePackage{fancyhdr}
\setlength{\headheight}{14.5pt}  % Fix fancyhdr warning about headheight
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\small\textit{\@doctitle}}
\fancyhead[R]{\small\seriesdocument{\@docnumber}}
\fancyfoot[C]{\thepage}
\renewcommand{\headrulewidth}{0.4pt}
\renewcommand{\footrulewidth}{0pt}

%% ========================================
%% Table of Contents Configuration
%% ========================================

\setcounter{tocdepth}{2}        % Include subsections in TOC

%% ========================================
%% Load Custom Style Packages
%% ========================================

\RequirePackage{cosmos-math}
\RequirePackage{cosmos-theorems}
\RequirePackage{cosmos-symbols}
\RequirePackage{cosmos-xref}

%% ========================================
%% Additional Configurations
%% ========================================

% Cleveref configuration (must come after theorem environments are defined)
\crefname{theorem}{Theorem}{Theorems}
\crefname{proposition}{Proposition}{Propositions}
\crefname{lemma}{Lemma}{Lemmas}
\crefname{corollary}{Corollary}{Corollaries}
\crefname{definition}{Definition}{Definitions}
\crefname{axiom}{Axiom}{Axioms}
\crefname{example}{Example}{Examples}
\crefname{remark}{Remark}{Remarks}

%% Equation numbering - number by section
\numberwithin{equation}{section}

%% ========================================
%% Lean4 Formalization Support
%% ========================================

%% Code listings package for Lean4 code
\RequirePackage{listings}
\RequirePackage{xcolor}

%% Lean4 language definition for listings
\lstdefinelanguage{Lean4}{
  morekeywords={def,theorem,lemma,structure,where,deriving,inductive,
    axiom,instance,class,namespace,end,open,variable,example,
    have,let,match,with,if,then,else,return,do,for,in,
    Type,Prop,Sort,Nat,Int,Bool,true,false,sorry,by,exact,
    rfl,simp,rw,intro,apply,fun,show,calc,suffices},
  sensitive=true,
  morecomment=[l]{--},
  morecomment=[n]{/-}{-/},
  morestring=[b]",
  literate={→}{{$\to$}}1 {←}{{$\leftarrow$}}1 {↔}{{$\leftrightarrow$}}1
           {∀}{{$\forall$}}1 {∃}{{$\exists$}}1 {λ}{{$\lambda$}}1
           {×}{{$\times$}}1 {⊕}{{$\oplus$}}1 {⊗}{{$\otimes$}}1
           {≤}{{$\leq$}}1 {≥}{{$\geq$}}1 {≠}{{$\neq$}}1
           {∈}{{$\in$}}1 {∉}{{$\notin$}}1 {⊆}{{$\subseteq$}}1
           {ℕ}{{$\mathbb{N}$}}1 {ℤ}{{$\mathbb{Z}$}}1 {ℚ}{{$\mathbb{Q}$}}1
           {ℝ}{{$\mathbb{R}$}}1 {ℂ}{{$\mathbb{C}$}}1
           {∧}{{$\land$}}1 {∨}{{$\lor$}}1 {¬}{{$\lnot$}}1
           {⟨}{{$\langle$}}1 {⟩}{{$\rangle$}}1,
}

%% Lean4 code style
\lstdefinestyle{lean4style}{
  language=Lean4,
  basicstyle=\ttfamily\small,
  keywordstyle=\color{blue}\bfseries,
  commentstyle=\color{gray}\itshape,
  stringstyle=\color{red},
  showstringspaces=false,
  breaklines=true,
  frame=single,
  framerule=0.5pt,
  rulecolor=\color{gray},
  backgroundcolor=\color{gray!5},
  xleftmargin=2em,
  xrightmargin=1em,
  aboveskip=1em,
  belowskip=1em,
  numbers=left,
  numberstyle=\tiny\color{gray},
  numbersep=8pt,
}

%% Default style for Lean4
\lstset{style=lean4style}

%% Lean4 verification margin notes
\newcommand{\leanverified}[2]{%
  \marginpar{\raggedright\footnotesize\textsf{\checkmark\ Lean4}\\[-2pt]
  \texttt{#1.#2}}}

\newcommand{\leanpartial}[1]{%
  \marginpar{\raggedright\footnotesize\textsf{$\circ$ Lean4}\\[-2pt]
  \texttt{#1}\\(partial)}}

\newcommand{\leanpending}{%
  \marginpar{\raggedright\footnotesize\textsf{$\circ$\ pending}}}

%% Environment for Lean4 code blocks in appendices
\lstnewenvironment{leancode}[1][]{%
  \lstset{style=lean4style,#1}%
}{}

%% Inline Lean4 code
\newcommand{\lean}[1]{\lstinline[style=lean4style]{#1}}

%% Lean4 source file reference
\newcommand{\leansource}[1]{\texttt{ComputationalCosmos/#1}}

\endinput
