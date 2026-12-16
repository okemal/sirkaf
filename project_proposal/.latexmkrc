# ==============================================================================
# .latexmkrc — LuaLaTeX + Biber build configuration for sirkafreport
# ==============================================================================
$pdf_mode        = 4;
$postscript_mode = 0;
$dvi_mode        = 0;

$lualatex   = 'lualatex -file-line-error -interaction=nonstopmode -halt-on-error -synctex=1 %O %S';
$biber      = 'biber %O %B';
$bibtex_use = 2;

$emulate_aux   = 1;
$aux_dir       = 'build';
$out_dir       = '.';
$max_repeat    = 5;
@default_files = ('main.tex');

push @generated_exts, 'run.xml', 'bcf', 'bbl', 'blg', 'synctex.gz', 'hd', 'nav', 'snm', 'vrb';
