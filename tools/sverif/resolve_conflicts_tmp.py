import sys
path, modes = sys.argv[1], sys.argv[2].split(",")
out = []
state = None
i = -1
ours = []
theirs = []
for l in open(path).read().split("\n"):
    if l.startswith("<<<<<<< "):
        state = "o"; i += 1; ours = []; theirs = []; continue
    if l.startswith("=======") and state == "o":
        state = "t"; continue
    if l.startswith(">>>>>>> ") and state == "t":
        m = modes[i]
        if m == "o": out += ours
        elif m == "t": out += theirs
        elif m == "b": out += ours + theirs
        elif m == "x": out += theirs + ours
        state = None
        continue
    if state == "o": ours.append(l)
    elif state == "t": theirs.append(l)
    else: out.append(l)
open(path, "w").write("\n".join(out))
