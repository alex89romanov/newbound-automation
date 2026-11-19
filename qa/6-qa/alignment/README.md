# 6-QA alignment audit

`pairs/` holds a before/after crop for each fix (before on top; 1× or 2× pixels). `final/` holds
the final shots: every state at 375 and 1440 with details on, and at a 720 px window and under CSS
zoom 2 at 1440. The REPORT lists each fix with its numbers.

## Running it

On a disposable test instance (never the live one), from the repo root:

```bash
python3 qa/6-qa/alignment/tools/fixtures.py <instance> . > ids.json       # sample data, throwaway secrets
python3 qa/6-qa/alignment/tools/make_states.py ids.json > states.json
python3 qa/6-qa/alignment/tools/run.py <instance> . states.json out                    # 375/768/1440, details off+on
python3 qa/6-qa/alignment/tools/run.py <instance> . states.json out-720 --widths 720   # 200 % browser zoom
python3 qa/6-qa/alignment/tools/run.py <instance> . states.json out-z2 --widths 1440 --zoom
python3 qa/6-qa/alignment/tools/summarize.py out/results.json          # failures grouped; also sigs|gaps|info
```

`states-empty.json` is the four tabs of an empty instance. `run.py` starts a throwaway headless
Chrome (`google-chrome` on `PATH`, its own temporary profile), signs in with a fresh admin session
from `tools/nb.py <instance> session`, loads each state fresh, runs `audit.js` in the page and saves
a screenshot per state. `--css file` appends CSS to the page first, to try a fix before editing the
store. Needs Python's `websockets` package.

`audit.js` checks A1–A7 in the page (DOM rects, canvas font metrics); `summarize.py sigs` compares
each component's computed style across all states (A8), `gaps` lists spacing families that vary.
