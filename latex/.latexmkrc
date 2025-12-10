# ==============================================================================
# latexmk configuration for The Computational Cosmos
# ==============================================================================

# Use pdflatex for PDF generation
$pdf_mode = 1;

# pdflatex command with options
$pdflatex = 'pdflatex -synctex=1 -interaction=nonstopmode -file-line-error %O %S';

# Alternative: Use lualatex for unicode-math support
# Uncomment the following lines to use lualatex instead of pdflatex:
# $pdf_mode = 4;
# $pdflatex = 'lualatex -synctex=1 -interaction=nonstopmode -file-line-error %O %S';

# Output directory
$out_dir = 'build';

# Use biber for bibliography processing
$bibtex_use = 2;
$biber = 'biber %O %S';

# Custom dependencies for making glossaries and indices
add_cus_dep('glo', 'gls', 0, 'run_makeglossaries');
add_cus_dep('acn', 'acr', 0, 'run_makeglossaries');

sub run_makeglossaries {
  my ($base_name, $path) = fileparse( $_[0] );
  pushd $path;
  my $return = system "makeglossaries", $base_name;
  popd;
  return $return;
}

# Clean additional extensions
$clean_ext = 'synctex.gz synctex.gz(busy) run.xml bbl bcf fdb_latexmk run tdo';

# Additional files to clean
@generated_exts = qw(aux bbl bcf blg fdb_latexmk fls log out synctex.gz toc);

# Ensure TEXINPUTS includes shared directory
ensure_path('TEXINPUTS', '../shared//');

# Preview continuously (for watch mode)
$preview_continuous_mode = 1;

# PDF viewer configuration (platform-dependent)
# Uncomment the appropriate line for your platform:

# macOS (using Skim)
# $pdf_previewer = 'open -a Skim';

# Linux (using evince)
# $pdf_previewer = 'evince';

# Windows
# $pdf_previewer = 'start';

# Generic PDF viewer
$pdf_previewer = 'start %O %S';

# Update PDF viewer on file change
$pdf_update_method = 4;

# Show CPU usage in output
$show_time = 1;

# Maximum number of runs
$max_repeat = 10;

# Diagnostic mode (set to 1 for more verbose output)
$diagnostics = 0;

# Warnings for missing citations and references
$warnings_as_errors = 0;

# Always run biber/bibtex
$bibtex_use = 2;

# ==============================================================================
# Functions
# ==============================================================================

# Function to ensure a path is in a search path variable
sub ensure_path {
    my ($varname, $dir) = @_;
    my $pathsep = ($^O eq 'MSWin32') ? ';' : ':';
    my $current = $ENV{$varname} || '';

    # Check if directory is already in path
    if ($current !~ /(?:^|$pathsep)\Q$dir\E(?:$pathsep|$)/) {
        # Add directory to path
        if ($current) {
            $ENV{$varname} = "$dir$pathsep$current";
        } else {
            $ENV{$varname} = $dir;
        }
    }
}

# ==============================================================================
# Post-processing hooks
# ==============================================================================

# Hook to run after successful compilation
$success_cmd = 'echo "Compilation successful: %D"';

# Hook to run if compilation fails
$failure_cmd = 'echo "Compilation failed: %D"';

# ==============================================================================
# Additional configurations
# ==============================================================================

# Use file-line-error style messages
$pdflatex =~ s/%O/-file-line-error %O/;

# Silence certain warnings (optional)
# $silent = 1;

# Generate PDF bookmarks
$pdflatex =~ s/%O/-shell-escape %O/ if $ENV{ENABLE_SHELL_ESCAPE};

# End of .latexmkrc
