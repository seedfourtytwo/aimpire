#!/usr/bin/env bash
# Puts the whole island in one file, dist/index.html, so it never waits for a second file that a viewer may block.
# Needs esbuild: npx esbuild, or ESBUILD=/path/to/esbuild.
set -euo pipefail
cd "$(dirname "$0")"; mkdir -p dist
${ESBUILD:-npx esbuild} play.js --bundle --format=iife --charset=utf8 --outfile=dist/game.js --log-level=warning
python3 - <<'P'
page, game = open('index.html').read(), open('dist/game.js').read()
tag = '<script type="module" src="play.js"></script>'
assert page.count(tag) == 1 and '</script' not in game.lower()
open('dist/index.html', 'w').write(page.replace(tag, '<script>\n' + game + '</script>'))
P
rm dist/game.js
