# ==============================================================================
# .latexmkrc — LuaLaTeX build configuration for Sirkaf Beamer Deck
# ==============================================================================
$pdf_mode        = 4;
$postscript_mode = 0;
$dvi_mode        = 0;

$lualatex   = 'lualatex -file-line-error -interaction=nonstopmode -halt-on-error -synctex=1 %O %S';
$emulate_aux   = 1;
$aux_dir       = 'build';
$out_dir       = '.';
$max_repeat    = 4;
@default_files = ('main.tex');

push @generated_exts, 'nav', 'snm', 'vrb', 'synctex.gz', 'hd';
