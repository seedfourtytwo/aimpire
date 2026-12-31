"""Put the page in one file, dist/index.html. With separate files an earlier page hung in the creator's desktop app."""
import re, pathlib
here = pathlib.Path(__file__).parent; order = ['blocks', 'matter', 'laws', 'hands', 'nature', 'names', 'land', 'lists', 'draw', 'forces', 'shapes', 'yard', 'bench']; js = []
for m in order:
    s = (here / f'{m}.js').read_text(); s = re.sub(r"(?:^|(?<=; ))import \{([^}]*)\} from '\./(\w+)\.js';", r'const {\1} = $\2;', s, flags=re.M)
    names = []
    for d in re.findall(r'^export (?:const|function\*?) (.*)$', s, re.M):
        names.append(re.match(r'\w+', d)[0])
    names += [n for d in re.findall(r'^export const (.*)$', s, re.M) for n in re.findall(r', (\w+) = ', re.sub(r'\([^()]*\)|\{[^{}]*\}|\[[^\[\]]*\]', '', d))]
    for d in re.findall(r'^export \{([^}]*)\};', s, re.M): names += [n.strip() for n in d.split(',')]
    s = re.sub(r'^export \{[^}]*\};\n?', '', s, flags=re.M); s = re.sub(r'^export ', '', s, flags=re.M)
    js.append(f'const ${m} = (() => {{\n{s}\nreturn {{ {", ".join(dict.fromkeys(names))} }};\n}})();')
page = (here / 'index.html').read_text().replace('<script type="module" src="bench.js"></script>', '<script type="module">\n' + '\n'.join(js) + '\n</script>')
(here / 'dist').mkdir(exist_ok=True); (here / 'dist/index.html').write_text(page); print(len(page) // 1024, 'KB')
