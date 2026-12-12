"""Observe both public unittest commands using the same interpreter."""
import ast
from pathlib import Path
import re
import subprocess
import sys

old, new = map(Path, sys.argv[1:])
source = ast.parse((old / 'test_observe_linux_link.py').read_bytes())
names = [method.name for cls in source.body if isinstance(cls, ast.ClassDef)
         for method in cls.body if isinstance(method, ast.FunctionDef) and method.name.startswith('test_')]
assert len(names) == 7
for name in [*names, None, 'unknown_name']:
    selector = 'test_observe_linux_link'
    if name:
        selector += '.ObserveLinuxLinkTests.' + name
    observations = []
    for cwd in [old, new]:
        p = subprocess.run([sys.executable, '-B', '-m', 'unittest', '-v', selector],
                           cwd=cwd, capture_output=True)
        output = re.sub(rb'(Ran [0-9]+ tests? in )[0-9.]+s', rb'\1<elapsed>s', p.stderr)
        observations.append((p.returncode, p.stdout, output))
    assert observations[0] == observations[1], (name, observations)
    assert observations[1][0] == (1 if name == 'unknown_name' else 0), name
    print(selector, observations[1][0])
