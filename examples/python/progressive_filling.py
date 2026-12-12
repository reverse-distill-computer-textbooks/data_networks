"""Offline max-min share for a fixed Boolean link-by-flow matrix."""
from math import inf, isfinite

def fill(links, caps):
    if not links or len(links) != len(caps) or not links[0]:
        raise ValueError("need at least one link and flow")
    n = len(links[0])
    if any(len(row) != n for row in links) or any(not isfinite(c) or c < 0 for c in caps):
        raise ValueError("require rectangular incidence and finite nonnegative capacities")
    if any(not any(row[i] for row in links) for i in range(n)):
        raise ValueError("unconstrained flow")
    live = [True]*n
    rate = [0.0]*n
    while any(live):
        limits = []
        for row, cap in zip(links, caps):
            count = sum(on and active for on, active in zip(row, live))
            free = cap - sum(x for on, x in zip(row, rate) if on)
            limits.append(max(0, free)/count if count else inf)
        j = min(range(len(links)), key=limits.__getitem__)
        for i in range(n):
            if live[i]:
                rate[i] += limits[j]
                if links[j][i]:
                    live[i] = False
    return rate

if __name__ == "__main__":
    for caps in ([4,6], [0,6]):
        print("rates "+", ".join(f"{x:.6f}" for x in fill([[True,True,False],[False,True,True]],caps)))
