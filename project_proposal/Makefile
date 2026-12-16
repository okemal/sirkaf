# ==============================================================================
# Makefile — Sirkaf Technical Specification Report (sirkafreport.cls)
# ==============================================================================

MAIN      := main
PDF       := $(MAIN).pdf
BUILD_DIR := build
LOG       := $(BUILD_DIR)/$(MAIN).log
BLG       := $(BUILD_DIR)/$(MAIN).blg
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
	@rm -f $(PREVIEW)/page-*.png
	pdftoppm -png -r 150 $(PDF) $(PREVIEW)/page
	@echo "Rendered PNG previews to $(PREVIEW)/"

check: $(PDF)
	@echo "=== Checking LaTeX log: $(LOG) ==="
	@! grep -E '^!|LaTeX Error:|Fatal error|^\./.*:[0-9]+:' $(LOG) || (echo "FAIL: LaTeX errors found" && exit 1)
	@echo "--- Undefined references / citations ---"
	@! grep -E 'Reference .* undefined|Citation .* undefined|There were undefined|Empty bibliography' $(LOG) || (echo "FAIL: Undefined references or citations" && exit 1)
	@echo "OK: Zero undefined references or citations"
	@echo "--- Overfull boxes ---"
	@! grep -E 'Overfull \\hbox|Overfull \\vbox' $(LOG) || (echo "FAIL: Overfull boxes detected" && exit 1)
	@echo "OK: Zero overfull boxes"
	@echo "--- Font / header warnings ---"
	@! grep -E 'Font Warning|Font shape .* undefined|Missing character|scrlayer-scrpage Warning' $(LOG) || (echo "FAIL: Font or header warnings found" && exit 1)
	@echo "OK: Zero font or header warnings"
	@echo "--- Biber log ---"
	@if [ -f $(BLG) ]; then ! grep -E 'WARN|ERROR' $(BLG) || (echo "FAIL: Biber warnings/errors found" && exit 1); echo "OK: Clean Biber run"; fi
	@echo "=== PDF Metadata & Font Audit ==="
	@pdfinfo $(PDF) | grep -E 'Title|Author|Subject|Pages|Page size|PDF version'
	@pdffonts $(PDF) | head -n 20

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
