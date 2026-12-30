# Building Celer Docs

From the repository root, build the current compiler with `cargo build --release --offline` and run `python3 docs/manual/build.py` on macOS. Open `docs/index.html` or extract `docs/Celer-Docs.zip`. The site needs no web server. Only `index.html` and the adjacent `site` directory are distributed.

Edit `guides.txt` in English, Russian and Ukrainian, separated by vertical bars. A single value is shared across locales. Keep slugs stable for bookmarks. Groups start with `@ `, pages with `# slug `, headings with `## `, and notes with `! `. Use `[link text](slug)` for article links.

Triple tildes enclose examples. The builder executes ordinary console examples in temporary directories and includes their output. Keep this input trusted. For interactive programs use `~~~ name.cel check`. Canvas examples are automatically checked without launching a window. Use `~~~ Terminal raw` for shell commands. A line beginning with `= ` imports a Studio example by stem. API blocks use `> module`. Tables, downloads and previews use `+ key`. The generator reads the compiler interface lists and includes the two game projects without build artifacts.

The visual shell and UI translations are in `site/app.js` and `site/style.css`. Regenerate after changes to refresh the ZIP. Do not edit generated `site/content.js` directly.
