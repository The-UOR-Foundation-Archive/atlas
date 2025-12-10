# ==============================================================================
# Makefile for The Computational Cosmos LaTeX Document Series
# ==============================================================================

# Document list in dependency order
DOCS = doc01-primitives \
       doc02-boundary \
       doc03-resonance \
       doc04-triality \
       doc05-computation \
       doc06-conservation \
       doc07-operators \
       doc08-substrates \
       doc09-holographic \
       doc10-ptchiral \
       doc11-modalities \
       doc12-constants

# Output directory
BUILD_DIR = build

# PDF targets
PDFS = $(addprefix $(BUILD_DIR)/, $(addsuffix .pdf, $(DOCS)))

.PHONY: all clean cleanall watch help tier1 tier2 tier3 list

# ==============================================================================
# Main Targets
# ==============================================================================

# Default: build all documents
all: $(PDFS)
	@echo ""
	@echo "=========================================="
	@echo "All documents compiled successfully!"
	@echo "=========================================="
	@echo ""

# Build specific document
$(BUILD_DIR)/%.pdf: %/main.tex
	@echo "=========================================="
	@echo "Building $*..."
	@echo "=========================================="
	@cd $* && TEXINPUTS=../shared//: latexmk -pdf -outdir=../$(BUILD_DIR) main.tex
	@mv $(BUILD_DIR)/main.pdf $(BUILD_DIR)/$*.pdf
	@echo "Completed: $(BUILD_DIR)/$*.pdf"
	@echo ""

# ==============================================================================
# Tier-based Builds
# ==============================================================================

# Build Tier I: Foundations (Documents 1-4)
tier1: $(BUILD_DIR)/doc01-primitives.pdf \
       $(BUILD_DIR)/doc02-boundary.pdf \
       $(BUILD_DIR)/doc03-resonance.pdf \
       $(BUILD_DIR)/doc04-triality.pdf
	@echo ""
	@echo "=========================================="
	@echo "Tier I (Foundations) complete!"
	@echo "=========================================="
	@echo ""

# Build Tier II: Semantics (Documents 5-8)
tier2: tier1 \
       $(BUILD_DIR)/doc05-computation.pdf \
       $(BUILD_DIR)/doc06-conservation.pdf \
       $(BUILD_DIR)/doc07-operators.pdf \
       $(BUILD_DIR)/doc08-substrates.pdf
	@echo ""
	@echo "=========================================="
	@echo "Tier II (Semantics) complete!"
	@echo "=========================================="
	@echo ""

# Build Tier III: Architecture (Documents 9-12)
tier3: tier2 \
       $(BUILD_DIR)/doc09-holographic.pdf \
       $(BUILD_DIR)/doc10-ptchiral.pdf \
       $(BUILD_DIR)/doc11-modalities.pdf \
       $(BUILD_DIR)/doc12-constants.pdf
	@echo ""
	@echo "=========================================="
	@echo "Tier III (Architecture) complete!"
	@echo "=========================================="
	@echo "All 12 documents successfully compiled!"
	@echo ""

# ==============================================================================
# Development Targets
# ==============================================================================

# Watch mode for active development (continuous compilation)
watch:
	@echo "Starting watch mode for all documents..."
	@echo "Press Ctrl+C to stop."
	@for doc in $(DOCS); do \
		echo "Watching $$doc..."; \
		(cd $$doc && latexmk -pdf -pvc -outdir=../$(BUILD_DIR) main.tex &) \
	done
	@wait

# Watch a specific document
watch-%:
	@echo "Watching $*..."
	@cd $* && TEXINPUTS=../shared//: latexmk -pdf -pvc -outdir=../$(BUILD_DIR) main.tex

# ==============================================================================
# Clean Targets
# ==============================================================================

# Clean auxiliary files (keep PDFs)
clean:
	@echo "Cleaning auxiliary files..."
	@for doc in $(DOCS); do \
		echo "Cleaning $$doc..."; \
		(cd $$doc && latexmk -c -outdir=../$(BUILD_DIR)) \
	done
	@echo "Clean complete."

# Clean everything including PDFs
cleanall:
	@echo "Removing all generated files..."
	@for doc in $(DOCS); do \
		echo "Cleaning $$doc..."; \
		(cd $$doc && latexmk -C -outdir=../$(BUILD_DIR)) \
	done
	@rm -rf $(BUILD_DIR)/*
	@echo "All generated files removed."

# ==============================================================================
# Utility Targets
# ==============================================================================

# List all documents
list:
	@echo "The Computational Cosmos Document Series:"
	@echo ""
	@echo "  Tier I: Foundations"
	@echo "    1. doc01-primitives       - The Primitives"
	@echo "    2. doc02-boundary         - The Boundary"
	@echo "    3. doc03-resonance        - The Resonance System"
	@echo "    4. doc04-triality         - The Triality Envelope"
	@echo ""
	@echo "  Tier II: Semantics"
	@echo "    5. doc05-computation      - Computation as Morphism"
	@echo "    6. doc06-conservation     - Truth and Conservation"
	@echo "    7. doc07-operators        - The Operators L, R, κ"
	@echo "    8. doc08-substrates       - The Category of Substrates"
	@echo ""
	@echo "  Tier III: Architecture"
	@echo "    9. doc09-holographic      - The Holographic Structure"
	@echo "   10. doc10-ptchiral         - PT-Chiral Duality"
	@echo "   11. doc11-modalities       - The Seven Modalities"
	@echo "   12. doc12-constants        - Physical Constants"
	@echo ""

# Help information
help:
	@echo "=========================================="
	@echo "The Computational Cosmos Build System"
	@echo "=========================================="
	@echo ""
	@echo "Main targets:"
	@echo "  all           - Build all 12 documents (default)"
	@echo "  tier1         - Build Tier I: Foundations (docs 1-4)"
	@echo "  tier2         - Build Tier II: Semantics (docs 5-8)"
	@echo "  tier3         - Build Tier III: Architecture (docs 9-12)"
	@echo "  list          - List all documents in the series"
	@echo ""
	@echo "Development targets:"
	@echo "  watch         - Watch all documents for changes"
	@echo "  watch-<doc>   - Watch specific document (e.g., watch-doc01-primitives)"
	@echo ""
	@echo "Clean targets:"
	@echo "  clean         - Remove auxiliary files (keep PDFs)"
	@echo "  cleanall      - Remove all generated files including PDFs"
	@echo ""
	@echo "Individual document targets:"
	@echo "  build/doc01-primitives.pdf   - Build Document 1"
	@echo "  build/doc02-boundary.pdf     - Build Document 2"
	@echo "  ... (and so on for all 12 documents)"
	@echo ""
	@echo "Note: Documents must be compiled in order due to"
	@echo "      cross-document references (doc01 before doc02, etc.)"
	@echo ""

# ==============================================================================
# Dependencies
# ==============================================================================

# Ensure build directory exists
$(BUILD_DIR):
	mkdir -p $(BUILD_DIR)

# Dependencies between documents (for cross-references)
$(BUILD_DIR)/doc02-boundary.pdf: $(BUILD_DIR)/doc01-primitives.pdf
$(BUILD_DIR)/doc03-resonance.pdf: $(BUILD_DIR)/doc02-boundary.pdf
$(BUILD_DIR)/doc04-triality.pdf: $(BUILD_DIR)/doc03-resonance.pdf
$(BUILD_DIR)/doc05-computation.pdf: $(BUILD_DIR)/doc04-triality.pdf
$(BUILD_DIR)/doc06-conservation.pdf: $(BUILD_DIR)/doc05-computation.pdf
$(BUILD_DIR)/doc07-operators.pdf: $(BUILD_DIR)/doc06-conservation.pdf
$(BUILD_DIR)/doc08-substrates.pdf: $(BUILD_DIR)/doc07-operators.pdf
$(BUILD_DIR)/doc09-holographic.pdf: $(BUILD_DIR)/doc08-substrates.pdf
$(BUILD_DIR)/doc10-ptchiral.pdf: $(BUILD_DIR)/doc09-holographic.pdf
$(BUILD_DIR)/doc11-modalities.pdf: $(BUILD_DIR)/doc10-ptchiral.pdf
$(BUILD_DIR)/doc12-constants.pdf: $(BUILD_DIR)/doc11-modalities.pdf
