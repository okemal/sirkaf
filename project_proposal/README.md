# Sirkaf (Alpha) — Technical Specification Report

Built with **LuaLaTeX (`LuaHBTeX`)**, **`sirkafreport.cls`** (software/clinical-safety adaptation of Swiss-engineering `edreport.cls`), `polyglossia` (English primary + Turkish + Arabic RTL), `biblatex` + `biber` (IEEE references), `acro` v3, `tabularray`, `siunitx`, and reproducible `TikZ` / `PGFPlots` vector figures.

## Requirements
- TeX Live 2024–2026 (`lualatex`, `biber`, `latexmk`)
- Fonts: `STIX Two Text`, `STIX Two Math`, `IBM Plex Sans`, `IBM Plex Mono` (TeX Live bundled) and `Noto Sans Arabic`

## Build & Verification
```bash
make          # Build main.pdf (keeps intermediates inside build/)
make check    # Strict log audit (errors, refs, overfull boxes, fonts, Biber)
make preview  # Render 150 DPI PNG page previews to build/preview/
make clean    # Remove build/ auxiliary files (keeps main.pdf)
make distclean # Remove build/ and main.pdf
```
