import os
base = 0x80400000
with open('src/linker.ld') as f: original = f.read()
apps = sorted(x[:-3] for x in os.listdir('src/bin') if x.endswith('.rs'))
try:
    for i, app in enumerate(apps):
        with open('src/linker.ld', 'w') as f: f.write(original.replace(hex(base), hex(base + i * 0x20000)))
        if os.system('cargo build --bin %s --release' % app): raise SystemExit(1)
finally:
    with open('src/linker.ld', 'w') as f: f.write(original)
