"""Stage the portable desktop application's shared HTML, preload and offline manual."""
import json,shutil,sys
from pathlib import Path
resources=Path(sys.argv[1])
app=resources/'app'
shutil.copytree('Studio/desktop',app,dirs_exist_ok=True)
shutil.copytree('Studio/ui',app/'ui',dirs_exist_ok=True)
(app/'ui/catalog.js').write_text('window.translationText='+json.dumps(Path('Studio/ui/translations.txt').read_text())+';')
shutil.copytree('docs/site',app/'docs/site',dirs_exist_ok=True)
shutil.copyfile('Studio/Reference.js',app/'docs/site/Reference.js')
(app/'docs/index.html').write_text(Path('docs/index.html').read_text().replace('</head>','<script defer src="site/Reference.js"></script></head>'))
shutil.copytree('Studio/examples',resources/'examples',dirs_exist_ok=True,ignore=shutil.ignore_patterns('build','.DS_Store'))
