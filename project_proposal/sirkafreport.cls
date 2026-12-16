% ==============================================================================
% sirkafreport.cls — Sirkaf Software & Clinical Safety Technical Report Class
% ==============================================================================
% Adapted from edreport.cls (Swiss-engineering LuaLaTeX template).
% Engine:  LuaLaTeX (LuaHBTeX 1.20+, TeX Live 2024–2026) recommended;
%          gracefully degrades under XeLaTeX.
% Base:    KOMA-Script scrreprt (A4, single-sided default; twoside supported)
% Fonts:   STIX Two Text + STIX Two Math + IBM Plex Sans/Condensed + IBM Plex Mono
%          + Noto Sans Arabic (RTL via polyglossia)
% ==============================================================================

\NeedsTeXFormat{LaTeX2e}[2024-06-01]
\ProvidesClass{sirkafreport}[2026/12/16 v1.0.0 Sirkaf Software & Clinical Safety Technical Report Class]

% ------------------------------------------------------------------------------
% 1. Engine Verification
% ------------------------------------------------------------------------------
\RequirePackage{iftex}
\ifTUTeX\else
  \ClassError{sirkafreport}{LuaLaTeX or XeLaTeX is required}{%
    This class uses OpenType fonts via fontspec and unicode-math.%
    \MessageBreak Compile with `lualatex` (recommended) or `latexmk`.%
  }
\fi
\ifxetex
  \ClassWarningNoLine{sirkafreport}{%
    Compiling with XeLaTeX. LuaLaTeX (LuaHBTeX) is strongly recommended for%
    full microtype font expansion, selnolig, and lua-widow-control%
  }
\fi

% ------------------------------------------------------------------------------
% 2. Modern Key-Value Class Options (LaTeX2e / l3keys)
% ------------------------------------------------------------------------------
\ExplSyntaxOn

\tl_new:N   \g_ed_status_tl
\tl_gset:Nn \g_ed_status_tl { review }

\bool_new:N \g_ed_monochrome_bool
\bool_new:N \g_ed_twoside_bool
\bool_new:N \g_ed_indent_bool
\bool_new:N \g_ed_watermark_bool

\DeclareKeys[sirkafreport]
  {
    status .choices:nn = { draft, review, released }
      { \tl_gset_eq:NN \g_ed_status_tl \l_keys_choice_tl },
    status .value_required:n = true,

    monochrome     .bool_gset:N = \g_ed_monochrome_bool,
    twoside        .bool_gset:N = \g_ed_twoside_bool,
    indent         .bool_gset:N = \g_ed_indent_bool,
    draftwatermark .bool_gset:N = \g_ed_watermark_bool,

    unknown .code:n =
      { \PassOptionsToClass { \CurrentOption } { scrreprt } }
  }

\ProcessKeyOptions[sirkafreport]

% Configure base KOMA-Script options from class switches
\bool_if:NTF \g_ed_twoside_bool
  { \PassOptionsToClass { twoside=true, open=right } { scrreprt } }
  { \PassOptionsToClass { oneside, open=any }        { scrreprt } }

\bool_if:NTF \g_ed_indent_bool
  { \PassOptionsToClass { parskip=false } { scrreprt } }
  { \PassOptionsToClass { parskip=half- } { scrreprt } }

% Export user-facing conditional helpers
\NewDocumentCommand{\edIfMonochrome}{mm}
  { \bool_if:NTF \g_ed_monochrome_bool {#1} {#2} }
\NewDocumentCommand{\edIfTwoSide}{mm}
  { \bool_if:NTF \g_ed_twoside_bool {#1} {#2} }
\NewDocumentCommand{\edIfWatermark}{mm}
  { \bool_if:NTF \g_ed_watermark_bool {#1} {#2} }
\NewDocumentCommand{\edStatusKey}{}{\g_ed_status_tl}

\ExplSyntaxOff

\LoadClass[
  a4paper,
  DIV=9,
  fontsize=10.5pt,
  headings=optiontoheadandtoc,
  numbers=noenddot,
  bibliography=totoc,
  listof=totoc,
  captions=tableheading,
]{scrreprt}

% ------------------------------------------------------------------------------
% 3. Page Geometry (A4, 150 mm Optimal Measure in Both Single & Two-Sided Mode)
% ------------------------------------------------------------------------------
\RequirePackage{geometry}
\edIfTwoSide{%
  \geometry{
    a4paper,
    inner=24mm,
    outer=30mm,
    bindingoffset=6mm,
    top=26mm,
    bottom=28mm,
    headheight=18pt,
    headsep=9mm,
    footskip=12mm,
    heightrounded,
  }%
}{%
  \geometry{
    a4paper,
    left=30mm,
    right=30mm,
    top=26mm,
    bottom=28mm,
    headheight=18pt,
    headsep=9mm,
    footskip=12mm,
    heightrounded,
  }%
}

% ------------------------------------------------------------------------------
% 4. Core Language, Math, Fonts & LuaLaTeX Microtypography
% ------------------------------------------------------------------------------
\RequirePackage{csquotes}

% Load amsmath & mathtools BEFORE unicode-math
\RequirePackage{amsmath}
\RequirePackage{mathtools}

\RequirePackage{fontspec}
\RequirePackage[
  math-style=ISO,
  bold-style=ISO,
  partial=upright,
  nabla=upright,
]{unicode-math}

% Swiss-Engineering Hybrid Font Stack (100% bundled in TeX Live 2026)
\setmainfont{STIXTwoText-Regular.otf}[
  BoldFont       = STIXTwoText-Bold.otf,
  ItalicFont     = STIXTwoText-Italic.otf,
  BoldItalicFont = STIXTwoText-BoldItalic.otf,
  Ligatures      = TeX,
  Numbers        = {Lining,Proportional},
]

\newfontfamily\edserifsemibold{STIXTwoText-SemiBold.otf}[
  ItalicFont     = STIXTwoText-SemiBoldItalic.otf,
  Ligatures      = TeX,
  Numbers        = {Lining,Proportional},
]

\setsansfont{IBMPlexSans-Regular.otf}[
  BoldFont       = IBMPlexSans-SemiBold.otf,
  ItalicFont     = IBMPlexSans-Italic.otf,
  BoldItalicFont = IBMPlexSans-SemiBoldItalic.otf,
  Scale          = MatchLowercase,
  Ligatures      = TeX,
  Numbers        = {Lining,Tabular},
]

\newfontfamily\sffamilybold{IBMPlexSans-Bold.otf}[
  BoldFont       = IBMPlexSans-Bold.otf,
  ItalicFont     = IBMPlexSans-BoldItalic.otf,
  Scale          = MatchLowercase,
  Ligatures      = TeX,
  Numbers        = {Lining,Tabular},
]

\newfontfamily\sffamilylight{IBMPlexSans-Light.otf}[
  BoldFont       = IBMPlexSans-Regular.otf,
  Scale          = MatchLowercase,
  Ligatures      = TeX,
  Numbers        = {Lining,Tabular},
]

\newfontfamily\sffamilycond{IBMPlexSansCondensed-Regular.otf}[
  BoldFont       = IBMPlexSansCondensed-SemiBold.otf,
  ItalicFont     = IBMPlexSansCondensed-Italic.otf,
  BoldItalicFont = IBMPlexSansCondensed-SemiBoldItalic.otf,
  Scale          = MatchLowercase,
  Ligatures      = TeX,
  Numbers        = {Lining,Tabular},
]

% Tracked uppercase sans for editorial kickers and labels
\newfontfamily\edkickerfont{IBMPlexSans-SemiBold.otf}[
  BoldFont       = IBMPlexSans-SemiBold.otf,
  Scale          = MatchLowercase,
  LetterSpace    = 9.0,
  Numbers        = {Lining,Tabular},
]

% Monospace with native OpenType Slashed Zero (+zero) for MPNs, hex, and nets
\setmonofont{IBMPlexMono-Regular.otf}[
  BoldFont       = IBMPlexMono-SemiBold.otf,
  ItalicFont     = IBMPlexMono-Italic.otf,
  BoldItalicFont = IBMPlexMono-SemiBoldItalic.otf,
  Scale          = MatchLowercase,
  RawFeature     = +zero,
]

\setmathfont{STIXTwoMath-Regular.otf}

% Multilingual support via polyglossia (English + Turkish) + native LuaHBTeX HarfBuzz Arabic RTL
\newfontfamily\arabicfont[Renderer=HarfBuzz,Script=Arabic,Scale=MatchLowercase]{Noto Sans Arabic}
\NewDocumentCommand{\textarabic}{m}{{\textdir TRT\arabicfont #1}}
\RequirePackage{polyglossia}
\setdefaultlanguage[variant=american]{english}
\setotherlanguage{turkish}

% Typographic leading and spacing rhythm (~130% baseline leading)
\linespread{1.08}
\frenchspacing
\emergencystretch=1.5em

% LuaLaTeX microtypographic excellence stack
\ifluatex
  \RequirePackage[
    activate={true,nocompatibility},
    final,
    protrusion=true,
    expansion=true,
    factor=1100,
    stretch=15,
    shrink=15,
  ]{microtype}
  \RequirePackage[english]{selnolig}
  \RequirePackage{lua-widow-control}
\else
  \RequirePackage[
    activate={true,nocompatibility},
    final,
    protrusion=true,
  ]{microtype}
  \clubpenalty=10000
  \widowpenalty=10000
  \displaywidowpenalty=10000
\fi

% Crisp vector engineering icons
\RequirePackage{fontawesome6}

% ------------------------------------------------------------------------------
% 5. Swiss-Engineering Color System (Color & Monochrome Print Mode)
% ------------------------------------------------------------------------------
\RequirePackage[table]{xcolor}

\definecolor{edInk}{HTML}{1A1F26}
\definecolor{edMuted}{HTML}{52606D}
\definecolor{edRule}{HTML}{CBD2D9}
\definecolor{edRuleDark}{HTML}{9AA5B1}
\definecolor{edSurface}{HTML}{F6F8FA}
\definecolor{edSurfaceAlt}{HTML}{EDF1F5}

\edIfMonochrome{%
  \definecolor{edPrimary}{HTML}{1F2933}
  \definecolor{edPrimaryTint}{HTML}{F0F2F5}
  \definecolor{edAccent}{HTML}{3E4C59}
  \definecolor{edAccentTint}{HTML}{F5F7FA}
  \definecolor{edPass}{HTML}{1F2933}
  \definecolor{edPassTint}{HTML}{F0F2F5}
  \definecolor{edWarn}{HTML}{3E4C59}
  \definecolor{edWarnTint}{HTML}{F2F4F7}
  \definecolor{edDanger}{HTML}{1A1F26}
  \definecolor{edDangerTint}{HTML}{ECEFF2}
  \definecolor{edDraft}{HTML}{3E4C59}
  \definecolor{edDraftTint}{HTML}{F2F4F7}
  \definecolor{edCopper}{HTML}{52606D}
  \definecolor{edMask}{HTML}{3E4C59}
  \definecolor{edPrepreg}{HTML}{D9E2EC}
  \definecolor{edCore}{HTML}{BCCCDC}
}{%
  \definecolor{edPrimary}{HTML}{0F4C81}
  \definecolor{edPrimaryTint}{HTML}{EDF3F8}
  \definecolor{edAccent}{HTML}{0E7490}
  \definecolor{edAccentTint}{HTML}{ECFEFF}
  \definecolor{edPass}{HTML}{166534}
  \definecolor{edPassTint}{HTML}{F0FDF4}
  \definecolor{edWarn}{HTML}{9A3412}
  \definecolor{edWarnTint}{HTML}{FFF7ED}
  \definecolor{edDanger}{HTML}{991B1B}
  \definecolor{edDangerTint}{HTML}{FEF2F2}
  \definecolor{edDraft}{HTML}{854D0E}
  \definecolor{edDraftTint}{HTML}{FEFCE8}
  \definecolor{edCopper}{HTML}{B45309}
  \definecolor{edMask}{HTML}{15803D}
  \definecolor{edPrepreg}{HTML}{D9E2EC}
  \definecolor{edCore}{HTML}{BCCCDC}
}

% Default document ink color (softer than harsh #000000, razor-sharp in print)
\AtBeginDocument{\color{edInk}}

% ------------------------------------------------------------------------------
% 6. Engineering Packages: Units, Tables, Graphics, Lists, Callouts, Refs
% ------------------------------------------------------------------------------
\RequirePackage{graphicx}
\RequirePackage{pdflscape}
\RequirePackage{float}
\RequirePackage{placeins}
\RequirePackage{enumitem}
\setlist{itemsep=0.25em, parsep=0pt, topsep=0.35em}
\setlist[itemize,1]{label=\textcolor{edPrimary}{\rule[0.35ex]{0.38em}{0.38em}}}
\setlist[itemize,2]{label=\textcolor{edMuted}{\textendash}}
\setlist[enumerate,1]{label=\textcolor{edPrimary}{\sffamily\bfseries\arabic*.}}

% SI Units & Engineering Numerals (ISO/IEC 80000)
\RequirePackage{siunitx}
\sisetup{
  mode                  = match,
  propagate-math-font   = true,
  reset-math-version    = false,
  reset-text-family     = false,
  reset-text-series     = false,
  text-family-to-math   = true,
  text-series-to-math   = true,
  per-mode              = symbol,
  uncertainty-mode      = separate,
  range-phrase          = {\textendash},
  range-units           = single,
  list-units            = single,
  group-separator       = {\,},
  group-minimum-digits  = 4,
  detect-all            = false,
}
% Additional clinical, biochemical & computing units
\DeclareSIUnit\pg{pg}
\DeclareSIUnit\ng{ng}
\DeclareSIUnit\pmol{pmol}
\DeclareSIUnit\nmol{nmol}
\DeclareSIUnit\umol{\micro\mole}
\DeclareSIUnit\dL{dL}
\DeclareSIUnit\mL{mL}
\DeclareSIUnit\MB{MB}
\DeclareSIUnit\GB{GB}
\DeclareSIUnit\KB{KB}
\DeclareSIUnit\day{d}

% Tables (Next-Generation LaTeX3 tabularray + booktabs + siunitx)
\RequirePackage{booktabs}
\RequirePackage{tabularray}
\UseTblrLibrary{booktabs,siunitx,varwidth}

% Captions & Subfigures
\RequirePackage{caption}
\RequirePackage{subcaption}
\captionsetup{
  font            = {small,sf},
  labelfont       = {bf,color=edPrimary},
  textfont        = {color=edInk},
  labelsep        = quad,
  justification   = justified,
  singlelinecheck = true,
  skip            = 7pt,
}
\captionsetup[table]{position=top, skip=6pt}
\captionsetup[sub]{font={footnotesize,sf}, labelfont={bf,color=edMuted}}

% Vector Graphics & Plots
\RequirePackage{tikz}
\usetikzlibrary{arrows.meta,positioning,calc,shapes.geometric,fit,backgrounds,decorations.pathreplacing}
\RequirePackage{pgfplots}
\pgfplotsset{compat=1.18}
\RequirePackage{pgfplotstable}

% Code Listings (YAML / Rust / CLI)
\RequirePackage{listings}
\lstset{
  basicstyle      = \ttfamily\footnotesize\color{edInk},
  backgroundcolor = \color{edSurface},
  frame           = leftline,
  framerule       = 2.2pt,
  rulecolor       = \color{edPrimary},
  xleftmargin     = 8pt,
  framexleftmargin= 6pt,
  aboveskip       = 8pt,
  belowskip       = 8pt,
  breaklines      = true,
  columns         = fullflexible,
  keepspaces      = true,
  showstringspaces= false,
}

% Callout Boxes & Badges
\RequirePackage[most]{tcolorbox}

% Bibliography (IEEE Standard via BibLaTeX + Biber)
\RequirePackage[
  backend=biber,
  style=ieee,
  sorting=none,
  doi=true,
  isbn=false,
  url=true,
  urldate=iso,
  date=iso,
  seconds=true,
]{biblatex}
\renewcommand*{\bibfont}{\normalfont\small}
\setlength{\bibitemsep}{0.45\baselineskip}

% Acronyms & Nomenclature (Pure LaTeX3 — no external makeindex pass)
\RequirePackage{acro}
\DeclareAcroProperty{unit}

% Last Page & Modern Cross-References
\RequirePackage{zref-lastpage}
\RequirePackage{zref-clever}
\zcsetup{
  cap = true,
  S   = true,
}

% Hyperlinks & PDF Bookmarks (loaded late)
\RequirePackage{hyperref}
\RequirePackage[numbered, open, openlevel=1]{bookmark}

\hypersetup{
  colorlinks    = true,
  linkcolor     = edPrimary,
  citecolor     = edAccent,
  urlcolor      = edPrimary,
  filecolor     = edPrimary,
  plainpages    = false,
  pdfpagelabels = true,
  pdfcreator    = {LuaLaTeX with sirkafreport.cls},
  pdfpagemode   = UseOutlines,
  pdfstartview  = FitH,
}

% ------------------------------------------------------------------------------
% 7. Document Control Metadata Store
% ------------------------------------------------------------------------------
\newcommand{\@edtitle}{Electronic Hardware Design Technical Report}
\newcommand{\@edsubtitle}{}
\newcommand{\@edshorttitle}{Hardware Design Report}
\newcommand{\@eddoctype}{HARDWARE DESIGN \& ENGINEERING REPORT}
\newcommand{\@eddocid}{DOC-HW-0000-001}
\newcommand{\@edproject}{Hardware Project}
\newcommand{\@edhardware}{PCB Rev A}
\newcommand{\@edrevision}{1.0}
\newcommand{\@eddate}{\today}
\newcommand{\@edauthor}{Hardware Engineering Team}
\newcommand{\@edreviewer}{Lead Systems Engineer}
\newcommand{\@edapprover}{Engineering Director}
\newcommand{\@edorganization}{Electronic Systems Engineering}
\newcommand{\@eddepartment}{}
\newcommand{\@edclassification}{Engineering Release}
\newcommand{\@edkeywords}{Electronic Design, PCB, Hardware Engineering, Technical Report}
\newcommand{\@edherofigure}{}

\NewDocumentCommand{\edtitle}{m}{\renewcommand{\@edtitle}{#1}}
\NewDocumentCommand{\edsubtitle}{m}{\renewcommand{\@edsubtitle}{#1}}
\NewDocumentCommand{\edshorttitle}{m}{\renewcommand{\@edshorttitle}{#1}}
\NewDocumentCommand{\eddoctype}{m}{\renewcommand{\@eddoctype}{#1}}
\NewDocumentCommand{\eddocid}{m}{\renewcommand{\@eddocid}{#1}}
\NewDocumentCommand{\edproject}{m}{\renewcommand{\@edproject}{#1}}
\NewDocumentCommand{\edhardware}{m}{\renewcommand{\@edhardware}{#1}}
\NewDocumentCommand{\edrevision}{m}{\renewcommand{\@edrevision}{#1}}
\NewDocumentCommand{\eddate}{m}{\renewcommand{\@eddate}{#1}}
\NewDocumentCommand{\edauthor}{m}{\renewcommand{\@edauthor}{#1}}
\NewDocumentCommand{\edreviewer}{m}{\renewcommand{\@edreviewer}{#1}}
\NewDocumentCommand{\edapprover}{m}{\renewcommand{\@edapprover}{#1}}
\NewDocumentCommand{\edorganization}{m}{\renewcommand{\@edorganization}{#1}}
\NewDocumentCommand{\eddepartment}{m}{\renewcommand{\@eddepartment}{#1}}
\NewDocumentCommand{\edclassification}{m}{\renewcommand{\@edclassification}{#1}}
\NewDocumentCommand{\edkeywords}{m}{\renewcommand{\@edkeywords}{#1}}
\NewDocumentCommand{\edherofigure}{m}{\renewcommand{\@edherofigure}{#1}}

% Public read accessors for frontmatter/tables
\newcommand{\getedtitle}{\@edtitle}
\newcommand{\getedsubtitle}{\@edsubtitle}
\newcommand{\getedshorttitle}{\@edshorttitle}
\newcommand{\geteddocid}{\@eddocid}
\newcommand{\getedproject}{\@edproject}
\newcommand{\getedhardware}{\@edhardware}
\newcommand{\getedrevision}{\@edrevision}
\newcommand{\geteddate}{\@eddate}
\newcommand{\getedauthor}{\@edauthor}
\newcommand{\getedreviewer}{\@edreviewer}
\newcommand{\getedapprover}{\@edapprover}
\newcommand{\getedorganization}{\@edorganization}
\newcommand{\getedclassification}{\@edclassification}

% Populate PDF XMP / Info metadata cleanly at begin document
\AtBeginDocument{%
  \hypersetup{%
    pdftitle    = {\@eddocid\space — \@edtitle},
    pdfauthor   = {\@edauthor},
    pdfsubject  = {\@edproject\space (\@edhardware, Rev.~\@edrevision)},
    pdfkeywords = {\@edkeywords},
  }%
}

% ------------------------------------------------------------------------------
% 8. Frontmatter / Mainmatter / Backmatter & Running Headers/Footers
% ------------------------------------------------------------------------------
\newif\if@mainmatter
\@mainmattertrue
\newif\if@edfrontmatter
\@edfrontmatterfalse

\newcommand{\edtotalpages}{\zref@extractdefault{LastPage}{page}{?}}

\NewDocumentCommand{\frontmatter}{}{%
  \cleardoublepage
  \@mainmatterfalse
  \@edfrontmattertrue
  \pagenumbering{roman}%
  \pagestyle{scrheadings}%
}

\NewDocumentCommand{\mainmatter}{}{%
  \cleardoublepage
  \@mainmattertrue
  \@edfrontmatterfalse
  \pagenumbering{arabic}%
  \pagestyle{scrheadings}%
}

\NewDocumentCommand{\backmatter}{}{%
  \cleardoublepage
  \@mainmatterfalse
  \@edfrontmatterfalse
}

\RequirePackage[
  automark,
  headsepline=0.4pt:\textwidth,
  footsepline=0.4pt:\textwidth,
  plainheadsepline=false,
  plainfootsepline=true,
]{scrlayer-scrpage}

\clearpairofpagestyles
\renewcommand*{\chaptermarkformat}{\chapapp~\thechapter\enskip\textcolor{edRule}{|}\enskip}
\addtokomafont{headsepline}{\color{edRule}}
\addtokomafont{footsepline}{\color{edRule}}
\setkomafont{pageheadfoot}{\sffamily\footnotesize\color{edMuted}}
\setkomafont{pagenumber}{\sffamily\footnotesize\bfseries\color{edInk}}

\ihead{\textcolor{edInk}{\bfseries\@eddocid}\enskip\textcolor{edRule}{|}\enskip\@edshorttitle}
\ohead{\headmark}

\ifoot*[\@edclassification\enskip\textcolor{edRule}{|}\enskip Rev.~\@edrevision]%
       {\@edclassification\enskip\textcolor{edRule}{|}\enskip Rev.~\@edrevision}
\ofoot*[\if@edfrontmatter{\pagemark}\else Page~\pagemark~of~\textcolor{edMuted}{\edtotalpages}\fi]%
       {\if@edfrontmatter{\pagemark}\else Page~\pagemark~of~\textcolor{edMuted}{\edtotalpages}\fi}

% Optional subtle diagonal draft watermark via native scrlayer
\edIfWatermark{%
  \DeclareNewLayer[
    background,
    contents={%
      \begin{tikzpicture}[remember picture, overlay]
        \node[
          rotate=45,
          scale=5.2,
          text=edRule,
          opacity=0.28,
          font=\sffamilybold,
        ] at (current page.center) {DRAFT\enskip REV.~\@edrevision};
      \end{tikzpicture}%
    }
  ]{ed.watermark}%
  \AddLayersToPageStyle{scrheadings}{ed.watermark}%
  \AddLayersToPageStyle{plain.scrheadings}{ed.watermark}%
}{}

% ------------------------------------------------------------------------------
% 9. KOMA-Script Swiss-Editorial Headings, Chapter Openers & TOC Styling
% ------------------------------------------------------------------------------
\setkomafont{disposition}{\sffamily\bfseries\color{edInk}}
\setkomafont{chapter}{\sffamily\bfseries\fontsize{21}{25}\selectfont\color{edInk}}
\setkomafont{section}{\sffamily\bfseries\fontsize{13.5}{16.5}\selectfont\color{edInk}}
\setkomafont{subsection}{\sffamily\bfseries\fontsize{11.5}{14.5}\selectfont\color{edInk}}
\setkomafont{subsubsection}{\sffamily\bfseries\fontsize{10.5}{13.5}\selectfont\color{edMuted}}
\setkomafont{paragraph}{\sffamily\bfseries\normalsize\color{edInk}}

% Color section numbers cleanly in edPrimary / edMuted
\renewcommand*{\sectionformat}{\textcolor{edPrimary}{\thesection}\autodot\enskip}
\renewcommand*{\subsectionformat}{\textcolor{edMuted}{\thesubsection}\autodot\enskip}
\renewcommand*{\subsubsectionformat}{\textcolor{edMuted}{\thesubsubsection}\autodot\enskip}

% Refined Swiss-Editorial Chapter Opener
\RedeclareSectionCommand[
  beforeskip=0pt,
  afterskip=20pt,
]{chapter}

\RedeclareSectionCommand[
  beforeskip=-2.0ex plus -0.6ex minus -0.2ex,
  afterskip=0.85ex plus 0.2ex,
]{section}

\RedeclareSectionCommand[
  beforeskip=-1.5ex plus -0.4ex minus -0.2ex,
  afterskip=0.6ex plus 0.15ex,
]{subsection}

\RedeclareSectionCommand[
  beforeskip=-1.1ex plus -0.3ex minus -0.1ex,
  afterskip=0.45ex plus 0.1ex,
]{subsubsection}

% Track appendix state cleanly for chapter/appendix opener formatting
\newif\if@edappendix
\@edappendixfalse
\AddToHook{cmd/appendix/after}{\@edappendixtrue}

% Format chapter number with leading zero for single digits (01, 02, ...)
\newcommand{\ed@padchapter}{%
  \ifnum\value{chapter}<10 0\thechapter\else\thechapter\fi
}

\renewcommand*{\chapterlinesformat}[3]{%
  \begingroup
    \parindent=0pt\relax
    \if\relax\detokenize{#2}\relax
      % Unnumbered chapter (Front matter, Bibliography, etc.)
      \noindent\makebox[0pt][l]{\textcolor{edPrimary}{\rule{26mm}{1.8pt}}}%
      \textcolor{edRule}{\rule{\textwidth}{0.5pt}}\par
      \vspace{9pt}%
      \raggedright #3\par
    \else
      % Numbered chapter or Appendix
      \noindent{\edkickerfont\footnotesize\color{edPrimary}%
        \MakeUppercase{\chapapp}\enskip
        \if@edappendix\thechapter\else\ed@padchapter\fi}\par
      \vspace{5pt}%
      \noindent\makebox[0pt][l]{\textcolor{edPrimary}{\rule{26mm}{1.8pt}}}%
      \textcolor{edRule}{\rule{\textwidth}{0.5pt}}\par
      \vspace{9pt}%
      \raggedright #3\par
    \fi
  \endgroup
}

% Optional editorial lead-in paragraph immediately below \chapter{...}
\NewDocumentCommand{\chapterlead}{m}{%
  \vspace{-8pt}%
  \begingroup
    \noindent\sffamily\fontsize{10}{14.2}\selectfont\color{edMuted}#1\par
  \endgroup
  \vspace{12pt}%
}

% Clean Table of Contents, List of Figures & List of Tables
\setcounter{tocdepth}{2}
\setcounter{secnumdepth}{3}

\DeclareTOCStyleEntry[
  beforeskip=8pt plus 1pt,
  entryformat=\sffamily\bfseries\color{edInk},
  pagenumberformat=\sffamily\bfseries\color{edPrimary},
  linefill=\TOCLineLeaderFill,
]{chapter}{chapter}

\DeclareTOCStyleEntry[
  beforeskip=2pt,
  entryformat=\sffamily\small\color{edInk},
  pagenumberformat=\sffamily\small\color{edMuted},
]{section}{section}

\DeclareTOCStyleEntry[
  beforeskip=1pt,
  entryformat=\sffamily\footnotesize\color{edMuted},
  pagenumberformat=\sffamily\footnotesize\color{edMuted},
]{tocline}{subsection}

\DeclareTOCStyleEntry[
  entryformat=\sffamily\small\color{edInk},
  pagenumberformat=\sffamily\small\color{edMuted},
]{default}{figure}

\DeclareTOCStyleEntry[
  entryformat=\sffamily\small\color{edInk},
  pagenumberformat=\sffamily\small\color{edMuted},
]{default}{table}

% ------------------------------------------------------------------------------
% 10. Semantic Engineering Macros & Status Badges
% ------------------------------------------------------------------------------

% ISO 80000-2 Mathematical Engineering Helpers
\newcommand{\dd}{\mathop{}\!\mathrm{d}}      % Upright differential
\newcommand{\ee}{\mathrm{e}}                 % Upright Euler's constant
\newcommand{\jj}{\mathrm{j}}                 % Upright EE imaginary unit
\DeclareMathOperator{\Real}{Re}
\DeclareMathOperator{\Imag}{Im}
\NewDocumentCommand{\sub}{m}{\ifmmode_{\mathrm{#1}}\else\textsubscript{#1}\fi}

% Software & Clinical Identifiers (Slashed zero via IBM Plex Mono)
\NewDocumentCommand{\code}{m}{\leavevmode{\ttfamily\color{edInk}#1}}
\NewDocumentCommand{\crate}{m}{\leavevmode{\ttfamily\bfseries\color{edPrimary}#1}}
\NewDocumentCommand{\langtag}{m}{\leavevmode{\ttfamily\footnotesize\bfseries\color{edAccent}#1}}
\NewDocumentCommand{\net}{m}{{\ttfamily\small\color{edInk}#1}}
\NewDocumentCommand{\sig}{m}{{\ttfamily\small\color{edInk}#1}}
\NewDocumentCommand{\activelow}{m}{\ensuremath{\overline{\text{\ttfamily\small\color{edInk}#1}}}}
\NewDocumentCommand{\pin}{m}{{\sffamily\footnotesize\bfseries\color{edPrimary}#1}}
\NewDocumentCommand{\refdes}{m}{{\sffamily\bfseries\color{edInk}#1}}
\NewDocumentCommand{\mpn}{m}{{\ttfamily\footnotesize\color{edMuted}#1}}
\NewDocumentCommand{\reg}{m}{{\ttfamily\small\color{edPrimary}#1}}

% Visual PCB layer swatch for stackup tables
\NewDocumentCommand{\layerswatch}{m}{%
  \textcolor{#1}{\rule[-0.2ex]{1.15em}{1.35ex}}%
}

% Compact Typographic Status Pill Badges
\NewTCBox{\ed@badgebox}{ O{edPrimary} O{edPrimaryTint} }{%
  on line,
  arc           = 1.5pt,
  boxrule       = 0.5pt,
  colframe      = #1,
  colback       = #2,
  coltext       = #1,
  left          = 4pt,
  right         = 4pt,
  top           = 1.5pt,
  bottom        = 1.5pt,
  boxsep        = 0pt,
  fontupper     = \edkickerfont\fontsize{7.2}{8.5}\selectfont,
}

\ExplSyntaxOn
\NewDocumentCommand{\statusbadge}{m}{%
  \str_case_e:nnF { \str_uppercase:n {#1} }
    {
      {PASS}     { \ed@badgebox[edPass][edPassTint]{PASS} }
      {VERIFIED} { \ed@badgebox[edPass][edPassTint]{VERIFIED} }
      {RELEASED} { \ed@badgebox[edPass][edPassTint]{RELEASED} }
      {WARN}     { \ed@badgebox[edWarn][edWarnTint]{WARN} }
      {MARGINAL} { \ed@badgebox[edWarn][edWarnTint]{MARGINAL} }
      {REVIEW}   { \ed@badgebox[edAccent][edAccentTint]{IN~REVIEW} }
      {DRAFT}    { \ed@badgebox[edDraft][edDraftTint]{DRAFT} }
      {TBD}      { \ed@badgebox[edDraft][edDraftTint]{TBD} }
      {FAIL}     { \ed@badgebox[edDanger][edDangerTint]{FAIL} }
      {WAIVED}   { \ed@badgebox[edMuted][edSurface]{WAIVED} }
    }
    { \ed@badgebox[edPrimary][edPrimaryTint]{\MakeUppercase{#1}} }
}

% Render the document-level status badge from class option
\NewDocumentCommand{\edDocumentStatusBadge}{}{%
  \statusbadge{\g_ed_status_tl}%
}
\ExplSyntaxOff

% ------------------------------------------------------------------------------
% 11. Engineering Callout Environments & Requirement Traceability Cards
% ------------------------------------------------------------------------------
\tcbset{
  edcalloutbase/.style={
    enhanced,
    breakable       = false,
    sharp corners,
    boxrule         = 0pt,
    leftrule        = 2.6pt,
    arc             = 0pt,
    top             = 7pt,
    bottom          = 7pt,
    left            = 10pt,
    right           = 10pt,
    before skip     = 10pt plus 2pt minus 1pt,
    after skip      = 10pt plus 2pt minus 1pt,
    fonttitle       = \sffamily\bfseries\small,
    fontupper       = \normalfont\small,
    attach boxed title to top left={xshift=0pt, yshift=0pt},
    boxed title style={empty, left=10pt, right=6pt, top=6pt, bottom=0pt},
    toptitle        = 0pt,
    bottomtitle     = 0pt,
  },
}

% Design Note / Architecture Rationale
\newtcolorbox{designnote}[1][Design Note]{
  edcalloutbase,
  colframe = edAccent,
  colback  = edSurface,
  coltitle = edAccent,
  title    = {\faIcon{compass-drafting}\enskip #1},
}

% Clinical, Pharmacokinetic & Licensing Caution
\newtcolorbox{clinicalcaution}[1][Clinical \& Mathematical Caution]{
  edcalloutbase,
  colframe = edWarn,
  colback  = edWarnTint,
  coltitle = edWarn,
  title    = {\faIcon{flask}\enskip #1},
}

% Licensing & Provenance Callout
\newtcolorbox{licensenote}[1][Licensing \& Provenance Gate]{
  edcalloutbase,
  colframe = edPrimary,
  colback  = edPrimaryTint,
  coltitle = edPrimary,
  title    = {\faIcon{scale-balanced}\enskip #1},
}

% ESD / Thermal / Derating Caution (retained alias for compatibility)
\newtcolorbox{esdcaution}[1][Engineering Caution]{
  edcalloutbase,
  colframe = edWarn,
  colback  = edWarnTint,
  coltitle = edWarn,
  title    = {\faIcon{bolt}\enskip #1},
}

% High-Voltage / Regulatory / Safety Warning
\newtcolorbox{safetywarning}[1][Safety \& Compliance Warning]{
  edcalloutbase,
  colframe = edDanger,
  colback  = edDangerTint,
  coltitle = edDanger,
  title    = {\faIcon{triangle-exclamation}\enskip #1},
}

% Cross-Referenceable Engineering Requirement Card
\newcounter{edreq}
% Helper defined outside ExplSyntaxOn so \@currentlabel has proper @ catcode
\newcommand{\ed@setreqlabel}[2]{%
  \protected@edef\@currentlabel{#1}%
  \phantomsection
  \label{#2}%
}

\ExplSyntaxOn
\tl_new:N \l_ed_req_id_tl
\tl_new:N \l_ed_req_title_tl
\tl_new:N \l_ed_req_priority_tl
\tl_new:N \l_ed_req_verify_tl
\tl_new:N \l_ed_req_label_tl

\keys_define:nn { ed/req }
  {
    id       .tl_set:N = \l_ed_req_id_tl,
    title    .tl_set:N = \l_ed_req_title_tl,
    priority .tl_set:N = \l_ed_req_priority_tl,
    verify   .tl_set:N = \l_ed_req_verify_tl,
    label    .tl_set:N = \l_ed_req_label_tl,
    priority .initial:n = { Mandatory },
    verify   .initial:n = { Bench~Test },
  }

\NewDocumentEnvironment{requirement}{ m }
  {
    \group_begin:
    \keys_set:nn { ed/req } { #1 }
    \refstepcounter{edreq}
    \tl_if_empty:NF \l_ed_req_label_tl
      {
        \exp_args:NVV \ed@setreqlabel \l_ed_req_id_tl \l_ed_req_label_tl
      }
    \begin{tcolorbox}[
      enhanced,
      breakable    = false,
      sharp~corners,
      colback      = white,
      colframe     = edRule,
      boxrule      = 0.5pt,
      borderline~west = {2.8pt}{0pt}{edPrimary},
      colbacktitle = edSurface,
      coltitle     = edInk,
      titlerule    = 0.4pt,
      titlerule~style = {edRule},
      fonttitle    = \sffamily\small,
      fontupper    = \normalfont\small,
      left         = 10pt,
      right        = 10pt,
      top          = 7pt,
      bottom       = 7pt,
      toptitle     = 5.5pt,
      bottomtitle  = 5.5pt,
      before~skip  = 9pt~plus~2pt~minus~1pt,
      after~skip   = 9pt~plus~2pt~minus~1pt,
      title        = {%
        \begin{minipage}[t]{\linewidth}
          {\ttfamily\bfseries\color{edPrimary}\tl_use:N \l_ed_req_id_tl}%
          \enskip\textcolor{edRule}{|}\enskip
          {\bfseries\color{edInk}\tl_use:N \l_ed_req_title_tl}\par
          \vspace{2pt}%
          {\scriptsize\color{edMuted}%
            Priority:~\textcolor{edInk}{\bfseries\tl_use:N \l_ed_req_priority_tl}%
            \quad\textcolor{edRule}{|}\quad
            Verification:~\textcolor{edInk}{\bfseries\tl_use:N \l_ed_req_verify_tl}}%
        \end{minipage}%
      },
    ]
  }
  {
    \end{tcolorbox}
    \group_end:
  }
\ExplSyntaxOff

% Clickable Requirement Reference (renders styled ID e.g. REQ-PWR-01)
\NewDocumentCommand{\reqref}{m}{%
  \hyperref[#1]{{\ttfamily\footnotesize\bfseries\color{edPrimary}\ref*{#1}}}%
}

% Executive KPI Summary Strip (4 balanced metric cards)
\NewDocumentCommand{\edkpistrip}{mmmmmmmm}{%
  \begin{center}
    \begin{tblr}{
      width   = \textwidth,
      colspec = {X[c] @{\hspace{6pt}} X[c] @{\hspace{6pt}} X[c] @{\hspace{6pt}} X[c]},
      rowsep  = 0pt,
      colsep  = 0pt,
    }
      \ed@kpicard{#1}{#2} & \ed@kpicard{#3}{#4} & \ed@kpicard{#5}{#6} & \ed@kpicard{#7}{#8} \\
    \end{tblr}
  \end{center}
}

\newcommand{\ed@kpicard}[2]{%
  \begin{tcolorbox}[
    enhanced,
    sharp corners,
    colback      = edSurface,
    colframe     = edRule,
    boxrule      = 0.45pt,
    borderline north = {1.8pt}{0pt}{edPrimary},
    left         = 7pt,
    right        = 7pt,
    top          = 8pt,
    bottom       = 8pt,
    before skip  = 0pt,
    after skip   = 0pt,
    halign       = left,
  ]
    {\edkickerfont\fontsize{6.8}{8}\selectfont\color{edMuted}\raggedright\MakeUppercase{#1}\par}%
    \vspace{3pt}%
    {\sffamily\bfseries\fontsize{12.5}{14.5}\selectfont\color{edInk}\raggedright#2\par}%
  \end{tcolorbox}%
}

% ------------------------------------------------------------------------------
% 12. Hardware Engineering Table Environments (tabularray + booktabs + siunitx)
% ------------------------------------------------------------------------------

% Subtle continued-table templates for multi-page longtblr environments
\DefTblrTemplate{contfoot-text}{ed}{\sffamily\footnotesize\itshape\color{edMuted}Continued on next page\ldots}
\DefTblrTemplate{conthead-text}{ed}{\sffamily\footnotesize\itshape\color{edMuted}(continued)}
\DefTblrTemplate{caption-tag}{ed}{\sffamily\bfseries\small\color{edPrimary}\tablename\ \thetable}
\DefTblrTemplate{caption-sep}{ed}{\quad}
\DefTblrTemplate{caption-text}{ed}{\sffamily\small\color{edInk}\InsertTblrText{caption}}

\NewTblrTheme{edlong}{
  \SetTblrTemplate{contfoot-text}{ed}
  \SetTblrTemplate{conthead-text}{ed}
  \SetTblrTemplate{caption-tag}{ed}
  \SetTblrTemplate{caption-sep}{ed}
  \SetTblrTemplate{caption-text}{ed}
  \SetTblrStyle{caption}{halign=l}
}

% Plain theme for uncaptioned multi-page acronym/nomenclature lists
\DefTblrTemplate{firsthead,middlehead,lasthead}{edplain}{}
\DefTblrTemplate{firstfoot,middlefoot}{edplain}{%
  \UseTblrAlign{contfoot}%
  \UseTblrIndent{contfoot}%
  {\sffamily\footnotesize\itshape\color{edMuted}Continued on next page\ldots}%
}
\DefTblrTemplate{lastfoot}{edplain}{}
\NewTblrTheme{edplain}{
  \SetTblrTemplate{firsthead,middlehead,lasthead}{edplain}
  \SetTblrTemplate{firstfoot,middlefoot,lastfoot}{edplain}
}

% Common table styling helper: Swiss booktabs rules, sans tabular numerals
\SetTblrInner[tblr]{
  cells = {font=\sffamily\small},
}

% 12.1 Revision History Table
\NewTblrEnviron{edrevtblr}
\SetTblrInner[edrevtblr]{
  width     = \textwidth,
  colspec   = {Q[l,wd=11mm] Q[l,wd=22mm] Q[l,wd=28mm] Q[c,wd=20mm] X[l]},
  cells     = {font=\sffamily\footnotesize, valign=m},
  row{1}    = {font=\sffamily\footnotesize\bfseries, bg=edSurface, fg=edInk},
  rowsep    = 3.5pt,
  colsep    = 5pt,
  hlines    = {0.35pt, fg=edRule},
  hline{1}  = {0.9pt, fg=edInk},
  hline{2}  = {0.5pt, fg=edRuleDark},
  hline{Z}  = {0.9pt, fg=edInk},
}
\NewDocumentEnvironment{revtable}{O{} +b}{\begin{edrevtblr}{#1}#2\end{edrevtblr}}{}

% 12.2 Electrical Specifications Table (Parameter | Symbol | Conditions | Min | Typ | Max | Unit)
\NewTblrEnviron{edspectblr}
\SetTblrInner[edspectblr]{
  width     = \textwidth,
  colspec   = {
    X[2.2,l]
    Q[c,mode=math]
    X[2.1,l]
    Q[r]
    Q[r]
    Q[r]
    Q[l]
  },
  cells     = {font=\sffamily\footnotesize, valign=m},
  row{1}    = {font=\sffamily\footnotesize\bfseries, bg=edSurface, fg=edInk, mode=text},
  column{4-6} = {font=\sffamily\footnotesize},
  rowsep    = 3.2pt,
  colsep    = 4.5pt,
  hlines    = {0.3pt, fg=edRule},
  hline{1}  = {0.9pt, fg=edInk},
  hline{2}  = {0.5pt, fg=edRuleDark},
  hline{Z}  = {0.9pt, fg=edInk},
}
\NewDocumentEnvironment{spectable}{O{} +b}{\begin{edspectblr}{#1}#2\end{edspectblr}}{}

% 12.3 PCB Layer Stackup Table
\NewTblrEnviron{edstackuptblr}
\SetTblrInner[edstackuptblr]{
  width     = \textwidth,
  colspec   = {Q[c,wd=8mm] Q[l,wd=24mm] Q[l,wd=24mm] X[1.8,l] Q[r,wd=18mm] Q[r,wd=13mm] Q[r,wd=20mm]},
  cells     = {font=\sffamily\footnotesize, valign=m},
  row{1}    = {font=\sffamily\footnotesize\bfseries, bg=edSurface, fg=edInk},
  rowsep    = 3.2pt,
  colsep    = 4pt,
  hlines    = {0.3pt, fg=edRule},
  hline{1}  = {0.9pt, fg=edInk},
  hline{2}  = {0.5pt, fg=edRuleDark},
  hline{Z}  = {0.9pt, fg=edInk},
}
\NewDocumentEnvironment{stackuptable}{O{} +b}{\begin{edstackuptblr}{#1}#2\end{edstackuptblr}}{}

% 12.4 Connector / IC Pinout Table
\NewTblrEnviron{edpinouttblr}
\SetTblrInner[edpinouttblr]{
  width     = \textwidth,
  colspec   = {Q[c,wd=11mm] Q[l,wd=32mm] Q[c,wd=14mm] Q[l,wd=22mm] X[l]},
  cells     = {font=\sffamily\footnotesize, valign=m},
  row{1}    = {font=\sffamily\footnotesize\bfseries, bg=edSurface, fg=edInk},
  rowsep    = 3pt,
  colsep    = 5pt,
  hlines    = {0.3pt, fg=edRule},
  hline{1}  = {0.9pt, fg=edInk},
  hline{2}  = {0.5pt, fg=edRuleDark},
  hline{Z}  = {0.9pt, fg=edInk},
}
\NewDocumentEnvironment{pinouttable}{O{} +b}{\begin{edpinouttblr}{#1}#2\end{edpinouttblr}}{}

% 12.5 Requirements Verification & Compliance Matrix
\NewTblrEnviron{edvmatrixtblr}
\SetTblrInner[edvmatrixtblr]{
  width     = \textwidth,
  colspec   = {Q[l,wd=23mm] X[1.6,l] Q[l,wd=20mm] X[1.3,l] Q[l,wd=24mm] Q[c,wd=17mm]},
  cells     = {font=\sffamily\footnotesize, valign=m},
  row{1}    = {font=\sffamily\footnotesize\bfseries, bg=edSurface, fg=edInk},
  rowsep    = 3.5pt,
  colsep    = 4pt,
  hlines    = {0.3pt, fg=edRule},
  hline{1}  = {0.9pt, fg=edInk},
  hline{2}  = {0.5pt, fg=edRuleDark},
  hline{Z}  = {0.9pt, fg=edInk},
}
\NewDocumentEnvironment{vmatrixtable}{O{} +b}{\begin{edvmatrixtblr}{#1}#2\end{edvmatrixtblr}}{}

% 12.6 Multi-Page Bill of Materials (BOM) built on longtblr + IBM Plex Sans Condensed
\NewTblrEnviron{edbomtblr}
\SetTblrOuter[edbomtblr]{long, theme=edlong}
\SetTblrInner[edbomtblr]{
  width     = \textwidth,
  rowhead   = 1,
  colspec   = {
    Q[r,wd=6mm]
    Q[l,wd=16mm]
    Q[r,wd=6.5mm]
    X[2.2,l]
    Q[l,wd=14mm]
    Q[l,wd=23mm]
    Q[l,wd=28.5mm]
    Q[r,wd=13.5mm]
  },
  cells     = {font=\sffamilycond\fontsize{8.2}{10.2}\selectfont, valign=m},
  column{2} = {font=\sffamilycond\fontsize{8.2}{10.2}\selectfont\bfseries},
  column{7} = {font=\ttfamily\fontsize{7.2}{9.8}\selectfont, fg=edMuted},
  cell{1}{1-Z} = {font=\sffamilycond\fontsize{8.2}{10.2}\selectfont\bfseries, bg=edSurface, fg=edInk},
  rowsep    = 2.1pt,
  colsep    = 3.2pt,
  hlines    = {0.3pt, fg=edRule},
  hline{1}  = {0.9pt, fg=edInk},
  hline{2}  = {0.5pt, fg=edRuleDark},
  hline{Z}  = {0.9pt, fg=edInk},
}
\NewDocumentEnvironment{bomtable}{O{} O{} +b}{\begin{edbomtblr}[#1]{#2}#3\end{edbomtblr}}{}

% ------------------------------------------------------------------------------
% 13. Acronyms & Nomenclature List Templates (acro v3 + tabularray)
% ------------------------------------------------------------------------------
\acsetup{
  list/heading    = none,
  make-links      = false,
  pages/display   = none,
}

\NewAcroTemplate[list]{ed-abbrevs}{%
  \acronymsmapF{%
    \AcroAddRow{%
      \acrowrite{short} & \acrowrite{list} \\%
    }%
  }{\AcroAddRow{--- & \AcroRerun \\}}%
  \begin{longtblr}[theme=edplain, entry=none, label=none, expand=\AcronymTable]{
    width        = \textwidth,
    rowhead      = 1,
    colspec      = {Q[l,wd=28mm] X[l]},
    cells        = {font=\sffamily\small, valign=m},
    column{1}    = {font=\sffamily\small\bfseries, fg=edPrimary},
    cell{1}{1-Z} = {font=\sffamily\footnotesize\bfseries, bg=edSurface, fg=edInk},
    rowsep       = 2.7pt,
    colsep       = 6pt,
    hlines       = {0.28pt, fg=edRule},
    hline{1}     = {0.85pt, fg=edInk},
    hline{2}     = {0.5pt, fg=edRuleDark},
    hline{Z}     = {0.85pt, fg=edInk},
  }
    Abbreviation & Definition \\
    \AcronymTable
  \end{longtblr}%
}

\NewAcroTemplate[list]{ed-symbols}{%
  \acronymsmapF{%
    \AcroAddRow{%
      \acrowrite{short} & \acrowrite{list} & \acrowrite{unit} \\%
    }%
  }{\AcroAddRow{--- & \AcroRerun & --- \\}}%
  \begin{longtblr}[theme=edplain, entry=none, label=none, expand=\AcronymTable]{
    width        = \textwidth,
    rowhead      = 1,
    colspec      = {Q[l,wd=24mm] X[l] Q[r,wd=26mm]},
    cells        = {font=\sffamily\small, valign=m},
    column{1}    = {font=\normalfont\small, fg=edInk},
    column{3}    = {font=\sffamily\small, fg=edMuted},
    cell{1}{1-Z} = {font=\sffamily\footnotesize\bfseries, bg=edSurface, fg=edInk},
    rowsep       = 2.7pt,
    colsep       = 6pt,
    hlines       = {0.28pt, fg=edRule},
    hline{1}     = {0.85pt, fg=edInk},
    hline{2}     = {0.5pt, fg=edRuleDark},
    hline{Z}     = {0.85pt, fg=edInk},
  }
    Symbol & Description & Unit \\
    \AcronymTable
  \end{longtblr}%
}

\NewDocumentCommand{\printnomenclaturechapter}{}{%
  \addchap{Acronyms and Nomenclature}
  \section*{Abbreviations and Acronyms}
  \printacronyms[include=abbrev, template=ed-abbrevs, sort=true]
  \vspace{10pt}
  \section*{Symbols and Nomenclature}
  \printacronyms[include=symbol, template=ed-symbols, sort=false, display=all]
}

% ------------------------------------------------------------------------------
% 14. Swiss-Engineering Title Page (\maketitle)
% ------------------------------------------------------------------------------
\renewcommand{\maketitle}{%
  \begin{titlepage}
    \pagenumbering{Alph}
    \thispagestyle{empty}
    \begingroup
      \parindent=0pt
      \sffamily

      % --- Top Engineering Banner Strip ---
      \begin{tblr}{
        width   = \textwidth,
        colspec = {X[l] Q[r]},
        colsep  = 0pt,
        rowsep  = 0pt,
      }
        {\edkickerfont\footnotesize\color{edInk}\MakeUppercase{\@edorganization}%
         \if\relax\detokenize{\@eddepartment}\relax\else
           \enskip\textcolor{edRule}{|}\enskip{\normalfont\sffamily\footnotesize\color{edMuted}\@eddepartment}%
         \fi}
        &
        {\ttfamily\footnotesize\bfseries\color{edPrimary}\@eddocid}\enskip\edDocumentStatusBadge \\
      \end{tblr}
      \vspace{5pt}
      \noindent\textcolor{edPrimary}{\rule{\textwidth}{1.5pt}}\par

      \vspace{26mm}

      % --- Title Block Anchored by Architectural Vertical Accent Bar ---
      \noindent
      \begin{tblr}{
        width   = \textwidth,
        colspec = {Q[l,wd=0pt] X[l]},
        vline{1}= {3pt, fg=edPrimary},
        colsep  = 0pt,
        column{2} = {leftsep=14pt},
      }
        &
        {%
          {\edkickerfont\footnotesize\color{edPrimary}\@eddoctype}\par
          \vspace{10pt}%
          {\sffamilybold\fontsize{26}{31}\selectfont\color{edInk}\raggedright\@edtitle\par}%
          \if\relax\detokenize{\@edsubtitle}\relax\else
            \vspace{10pt}%
            {\sffamilylight\fontsize{13.5}{18.5}\selectfont\color{edMuted}\raggedright\@edsubtitle\par}%
          \fi
          \vspace{14pt}%
          {\sffamily\small\color{edMuted}%
            Project:\enskip\textcolor{edInk}{\bfseries\@edproject}%
            \quad\textcolor{edRule}{|}\quad
            Target Platform:\enskip\textcolor{edInk}{\bfseries\@edhardware}}%
        } \\
      \end{tblr}

      % --- Optional Hero Schematic / Board Render Slot ---
      \if\relax\detokenize{\@edherofigure}\relax
        \vfill
      \else
        \vspace{14mm}
        \begin{center}
          \@edherofigure
        \end{center}
        \vfill
      \fi

      % --- Bottom Document Control & Approval Metadata Grid ---
      \noindent{\edkickerfont\scriptsize\color{edMuted}DOCUMENT CONTROL SUMMARY}\par
      \vspace{5pt}
      \begin{tblr}{
        width     = \textwidth,
        colspec   = {Q[l,wd=29mm] X[l] Q[l,wd=27mm] X[l]},
        cells     = {font=\sffamily\footnotesize, valign=m},
        column{1,3} = {font=\sffamily\footnotesize\bfseries, fg=edMuted, bg=edSurface},
        column{2,4} = {fg=edInk},
        rowsep    = 4.5pt,
        colsep    = 6pt,
        hline{1}  = {1.0pt, fg=edInk},
        hline{Z}  = {1.0pt, fg=edInk},
        hline{2-Y}= {0.35pt, fg=edRule},
        vline{3}  = {0.35pt, fg=edRule},
      }
        Document ID    & {\ttfamily\bfseries\color{edPrimary}\@eddocid} & Revision       & Rev.~\@edrevision \\
        Author(s)      & \@edauthor                                     & Release Date   & \@eddate \\
        Reviewer       & \@edreviewer                                   & Target Platform & \@edhardware \\
        Approver       & \@edapprover                                   & Classification & \@edclassification \\
      \end{tblr}
    \endgroup
  \end{titlepage}
  \cleardoublepage
}

% ------------------------------------------------------------------------------
% 15. Landscape Engineering Sheet Helper (for Full-Page CAD Schematics)
% ------------------------------------------------------------------------------
\NewDocumentEnvironment{engineeringdrawing}{ m m m }{%
  % #1 = Drawing Title, #2 = Drawing Number, #3 = Sheet / Scale note
  \begin{landscape}
    \thispagestyle{empty}
    \noindent
    \begin{tcolorbox}[
      enhanced,
      sharp corners,
      width        = \linewidth,
      height       = \textheight,
      colback      = white,
      colframe     = edInk,
      boxrule      = 0.8pt,
      left         = 8mm,
      right        = 8mm,
      top          = 8mm,
      bottom       = 20mm,
      valign       = center,
      halign       = center,
      overlay={%
        % Engineering Drawing Title Block flush inside Bottom-Right Corner
        \node[anchor=south east, inner sep=0pt] at (interior.south east) {%
          \begin{tblr}{
            colspec   = {Q[l,wd=32mm] Q[l,wd=48mm] Q[l,wd=28mm] Q[l,wd=24mm]},
            cells     = {font=\sffamily\scriptsize, valign=m},
            rowsep    = 2.5pt,
            colsep    = 5pt,
            hline{1,2}= {0.6pt, fg=edInk},
            vline{1,2,3,4}= {0.5pt, fg=edInk},
            row{1}    = {bg=edSurface},
          }
            \textbf{ORGANIZATION} & \textbf{DRAWING TITLE} & \textbf{DRAWING NO.} & \textbf{REVISION} \\
            \@edorganization & \textbf{#1} & {\ttfamily\bfseries\color{edPrimary}#2} & Rev.~\@edrevision \\
            \textbf{PROJECT} & \@edproject\ (\@edhardware) & \textbf{SHEET / SCALE} & #3 \\
          \end{tblr}%
        };
      },
    ]
}{%
    \end{tcolorbox}
  \end{landscape}
}

\endinput
