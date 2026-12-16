# ==============================================================================
# Makefile — Sirkaf December 21 LuaLaTeX Beamer Deck
# ==============================================================================

MAIN      := main
PDF       := $(MAIN).pdf
BUILD_DIR := build
LOG       := $(BUILD_DIR)/$(MAIN).log
PREVIEW   := $(BUILD_DIR)/preview

.PHONY: all $(PDF) watch preview check fonts clean distclean help

all: $(PDF)

$(PDF):
	@mkdir -p $(BUILD_DIR)
	latexmk $(MAIN).tex

watch:
	@mkdir -p $(BUILD_DIR)
	latexmk -pvc $(MAIN).tex

preview: $(PDF)
	@mkdir -p $(PREVIEW)
	@rm -f $(PREVIEW)/slide-*.png
	pdftoppm -png -r 150 $(PDF) $(PREVIEW)/slide
	@echo "Rendered slide previews to $(PREVIEW)/"

check: $(PDF)
	@echo "=== Checking Beamer log: $(LOG) ==="
	@! grep -E '^!|LaTeX Error:|Fatal error|^\./.*:[0-9]+:' $(LOG) || (echo "FAIL: LaTeX errors found" && exit 1)
	@echo "--- Undefined references ---"
	@! grep -E 'Reference .* undefined|There were undefined' $(LOG) || (echo "FAIL: Undefined references found" && exit 1)
	@echo "OK: Zero undefined references"
	@echo "--- Overfull boxes ---"
	@! grep -E 'Overfull \\hbox|Overfull \\vbox' $(LOG) || (echo "FAIL: Overfull boxes detected on slides" && exit 1)
	@echo "OK: Zero overfull boxes"
	@echo "--- Font warnings ---"
	@! grep -E 'Font Warning|Font shape .* undefined|Missing character' $(LOG) || (echo "FAIL: Font warnings or missing glyphs found" && exit 1)
	@echo "OK: Zero font warnings"
	@pdfinfo $(PDF) | grep -E 'Title|Author|Pages|Page size|PDF version'

fonts: $(PDF)
	@pdffonts $(PDF)

clean:
	latexmk -c $(MAIN).tex
	rm -rf $(BUILD_DIR)

distclean:
	latexmk -C $(MAIN).tex
	rm -rf $(BUILD_DIR) $(PDF) $(MAIN).synctex.gz

help:
	@echo "Targets: all | watch | preview | check | fonts | clean | distclean"
