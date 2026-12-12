"""Independent check of the induction lemma (no shared code with engine/).

For every colour-balanced set S of top-floor cells of the L x M x H box, list
all domino tilings of the box minus S, join two tilings when they differ by
re-matching the cells of two or three of their dominoes along a single cycle
(length 4 or 6), and check that every connected component contains a tiling
with a cut at one of the given heights.

Usage: python -B verify_lemma.py L M H CUT[,CUT...]
"""
import sys
from itertools import combinations


def tilings(cells):
    """All perfect matchings of the grid graph on `cells`, as frozensets of
    2-element frozensets. Cells are (x, y, z) tuples."""
    order = sorted(cells, key=lambda c: (c[2], c[1], c[0]))
    out = []

    def rec(free, acc):
        if not free:
            out.append(frozenset(acc))
            return
        c = min(free, key=lambda c: (c[2], c[1], c[0]))
        x, y, z = c
        for d in ((x + 1, y, z), (x, y + 1, z), (x, y, z + 1)):
            if d in free:
                rest = free - {c, d}
                acc.append(frozenset((c, d)))
                rec(rest, acc)
                acc.pop()

    rec(frozenset(order), [])
    return out


def adjacent(a, b):
    return sum(abs(p - q) for p, q in zip(a, b)) == 1


def matchings_on(cells):
    """Perfect matchings of the grid graph induced on a small cell set."""
    cells = list(cells)
    if not cells:
        return [[]]
    c, rest = cells[0], cells[1:]
    res = []
    for d in rest:
        if adjacent(c, d):
            others = [e for e in rest if e != d]
            for m in matchings_on(others):
                res.append([frozenset((c, d))] + m)
    return res


def single_cycle(m1, m2):
    """True if the symmetric difference of two matchings on the same cells is
    one cycle covering all of them."""
    edges = set(m1) ^ set(m2)
    if not edges:
        return False
    nbr = {}
    for e in edges:
        a, b = tuple(e)
        nbr.setdefault(a, []).append(b)
        nbr.setdefault(b, []).append(a)
    start = next(iter(nbr))
    seen, prev, cur = {start}, None, start
    while True:
        nxt = [v for v in nbr[cur] if v != prev]
        if not nxt:
            break
        prev, cur = cur, nxt[0]
        if cur == start:
            break
        seen.add(cur)
    return len(seen) == len(nbr)


def groups(doms):
    """Sets of 2 or 3 dominoes that are connected through cell adjacency.
    Consecutive dominoes along an alternating cycle share an adjacent cell
    pair, so every move cycle's dominoes form such a connected group."""
    touch = {d: set() for d in doms}
    for a, b in combinations(doms, 2):
        if any(adjacent(p, q) for p in a for q in b):
            touch[a].add(b)
            touch[b].add(a)
    seen = set()
    for a in doms:
        for b in touch[a]:
            g2 = frozenset((a, b))
            if g2 not in seen:
                seen.add(g2)
                yield tuple(g2)
            for c in touch[a] | touch[b]:
                if c not in g2:
                    g3 = g2 | {c}
                    if g3 not in seen:
                        seen.add(g3)
                        yield tuple(g3)


def neighbours(t):
    res = []
    for group in groups(list(t)):
        cells = [c for dm in group for c in dm]
        # a cycle of length 4 or 6 fits in a 2x2x2 cube or a 2x3 rectangle
        span = sorted(max(c[i] for c in cells) - min(c[i] for c in cells) for i in range(3))
        if span[2] > 2 or span[1] > 1:
            continue
        for m in matchings_on(cells):
            if set(m) != set(group) and single_cycle(group, m):
                res.append((t - set(group)) | frozenset(m))
    return res


def has_cut(t, c):
    return not any({a[2], b[2]} == {c - 1, c} for a, b in map(tuple, t))


def check_mask(args):
    L, M, H, cuts, mask = args
    top = [(x, y, H - 1) for y in range(M) for x in range(L)]
    S = {top[b] for b in range(L * M) if mask >> b & 1}
    cells = [(x, y, z) for z in range(H) for y in range(M) for x in range(L) if (x, y, z) not in S]
    if sum(1 if sum(c) % 2 == 0 else -1 for c in cells) != 0:
        return mask, 0, 0, 0
    ts = tilings(cells)
    index = {t: i for i, t in enumerate(ts)}
    comp = [-1] * len(ts)
    ncomp, bad = 0, 0
    for s in range(len(ts)):
        if comp[s] >= 0:
            continue
        comp[s] = ncomp
        stack, good = [s], False
        while stack:
            i = stack.pop()
            if not good and any(has_cut(ts[i], c) for c in cuts):
                good = True
            for nb in neighbours(ts[i]):
                j = index[nb]
                if comp[j] < 0:
                    comp[j] = ncomp
                    stack.append(j)
        ncomp += 1
        bad += not good
    return mask, len(ts), ncomp, bad


def main():
    from multiprocessing import Pool
    L, M, H = map(int, sys.argv[1:4])
    cuts = [int(c) for c in sys.argv[4].split(',')]
    procs = int(sys.argv[5]) if len(sys.argv) > 5 else 4
    jobs = [(L, M, H, cuts, mask) for mask in range(1 << (L * M))]
    total, checked, failures = 0, 0, 0
    with Pool(procs) as pool:
        for mask, n, ncomp, bad in pool.imap_unordered(check_mask, jobs):
            if n == 0:
                continue
            checked += 1
            total += n
            if bad:
                failures += 1
                print("FAIL mask", format(mask, "0%db" % (L * M)), "tilings", n, "components", ncomp, "bad", bad, flush=True)
    print("verify %dx%dx%d cuts=%s: %d tileable top sets, %d tilings, %d failing sets"
          % (L, M, H, sys.argv[4], checked, total, failures))


if __name__ == "__main__":
    main()
