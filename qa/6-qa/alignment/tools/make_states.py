#!/usr/bin/env python3
"""make_states.py <ids.json from fixtures.py> > states.json: the audit's states with this instance's ids."""
import json, re, sys
from pathlib import Path
ids = json.loads(Path(sys.argv[1]).read_text())
t = (Path(__file__).parent / 'states.template.json').read_text()
print(re.sub(r'@(\w+)\.(\w+)@', lambda m: ids[m.group(1)][m.group(2)], t))
