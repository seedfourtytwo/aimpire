"""Put each page in one file: dist/index.html (the workbench) and dist/fire.html (the slice). With separate files an earlier page hung in the creator's desktop app."""
import re, pathlib
here = pathlib.Path(__file__).parent; (here / 'dist').mkdir(exist_ok=True)
CORE = ['blocks', 'matter', 'laws', 'hands', 'nature', 'names', 'land']
PAGES = {'index.html': CORE + ['lists', 'draw', 'forces', 'shapes', 'yard', 'bench'], 'fire.html': CORE + ['slice', 'forces', 'shapes', 'fire']}
def module(m):
    s = (here / f'{m}.js').read_text(); s = re.sub(r"(?:^|(?<=; ))import \{([^}]*)\} from '\./(\w+)\.js';", lambda q: f"const {{{q[1].replace(' as ', ': ')}}} = ${q[2]};", s, flags=re.M)
    names = [re.match(r'\w+', d)[0] for d in re.findall(r'^export (?:const|function\*?) (.*)$', s, re.M)]
    names += [n for d in re.findall(r'^export const (.*)$', s, re.M) for n in re.findall(r', (\w+) = ', re.sub(r'\([^()]*\)|\{[^{}]*\}|\[[^\[\]]*\]', '', d))]
    for d in re.findall(r'^export \{([^}]*)\};', s, re.M): names += [n.strip() for n in d.split(',')]
    s = re.sub(r'^export \{[^}]*\};\n?', '', s, flags=re.M); s = re.sub(r'^export ', '', s, flags=re.M)
    return f'const ${m} = (() => {{\n{s}\nreturn {{ {", ".join(dict.fromkeys(names))} }};\n}})();'
for page, order in PAGES.items():
    out = re.sub(r'<script type="module" src="\w+\.js"></script>', lambda _: '<script type="module">\n' + '\n'.join(map(module, order)) + '\n</script>', (here / page).read_text())
    (here / 'dist' / page).write_text(out); print(page, len(out) // 1024, 'KB')
