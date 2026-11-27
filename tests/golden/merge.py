import sys
from pathlib import Path

TEXTWIDTH = 73

def norm(data):
    return data.decode('latin-1').replace('\r\n', '\n')

def merge(file_text, out_text):
    if not out_text:
        return file_text
    if '\n' not in out_text and any(l.startswith('[') for l in file_text.split('\n')):
        pos = 0
        lines = []
        for line in file_text.split('\n'):
            if line.startswith('['):
                line = '[' + out_text[pos:pos + TEXTWIDTH] + line[1:]
                pos += TEXTWIDTH
            lines.append(line)
        return '\n'.join(lines)
    if out_text.startswith('#'):
        return out_text + file_text
    return file_text + out_text

raw, fixtures = Path(sys.argv[1]), Path(sys.argv[2])
for f in sorted(raw.glob('*.file')):
    name = f.stem
    text = merge(norm(f.read_bytes()), norm((raw / (name + '.stdout')).read_bytes()))
    if not text.strip():
        print(f'{name}: no output, fixture not written')
        continue
    (fixtures / (name + '.txt')).write_text(text, encoding='utf-8')
    print(f'{name}: {text.count(chr(10))} lines')
