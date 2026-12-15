CompassKB (Alpha) — LaTeX Project Source
========================================

Requirements
------------
- TeX Live with LuaLaTeX (lualatex)
- Fonts: Inter (Regular, SemiBold, Italic, SemiBoldItalic; via TeX Live `inter` package or system fontconfig) and Noto Sans Mono
- Standard TeX Live packages: KOMA-Script (scrartcl, scrlayer-scrpage),
  babel, fontspec, microtype, setspace, ragged2e, booktabs, tabularx,
  longtable, array, caption, float, xcolor, amsmath, amssymb, hyperref,
  bookmark, listings, graphicx

Build Instructions
------------------
Run LuaLaTeX twice from this directory to resolve the Table of Contents and
cross-references:

    lualatex -interaction=nonstopmode main.tex
    lualatex -interaction=nonstopmode main.tex

Output: main.pdf (A4 paper, 210mm x 297mm)
