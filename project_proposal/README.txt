CompassKB (Alpha) — LaTeX Project Source
========================================

Requirements
------------
- TeX Live with LuaLaTeX (lualatex)
- System fonts: Inter (Regular, SemiBold, Italic, SemiBoldItalic) and Noto Sans Mono
- Standard TeX Live packages: KOMA-Script (scrartcl, scrlayer-scrpage),
  polyglossia, fontspec, microtype, booktabs, tabularx, longtable, xcolor,
  luamplib, hyperref, listings, graphicx

Build Instructions
------------------
Run LuaLaTeX twice from this directory to resolve the Table of Contents and
cross-references:

    lualatex -interaction=nonstopmode main.tex
    lualatex -interaction=nonstopmode main.tex

Output: main.pdf (A4 paper, 210mm x 297mm)
