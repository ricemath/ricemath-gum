Fix review finding: ruff PLC0207 in tools/matlab/gen_mex.py. Plan: look at the line, fix it, run lint check.
fixed line 106 maxsplit=1; ruff run
