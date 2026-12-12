# PC-4168 work log: connectivity of 3D box dimer tilings by 4- and 6-cycle moves

## 2026-12-12: status and literature

- Physics Commons issue search for "PC-4168", "domino", "trit" and "tilings" found no submission for this problem.
- Problem: the move graph on perfect matchings of the box [n1]×[n2]×[n3] (every side ≥ 2, even volume) uses alternating simple cycles of length 4 or 6. Is it connected for every box?
- Known results:
  - Duplex regions D×[0,2] are connected by flips and trits (Milet thesis arXiv 1503.04617, Prop. 3.12). This covers every box with a side equal to 2.
  - Connectivity holds after refinement (Freire–Klivans–Milet–Saldanha arXiv 1702.00798, Thm 1). Without refinement it is open even for boxes (their §10).
  - Every tiling admits a cycle of length ≤ 6 (Hartarsky–Lichev–Toninelli arXiv 2304.10930).
  - The 2025 survey (Klivans–Saldanha arXiv 2507.22625) states the box question as open (Question 4.3). It gives 4×4×4 data: 5,051,532,105 tilings, 93 flip components and a trit graph between them (Fig. 15).
- Saldanha, *Domino tilings of cylinders: connected components under flips and normal distribution of the twist* (arXiv 2007.09500, EJC 2021):
  - Thm 6: for regular disks D containing a 2×3 rectangle, flips and trits have a giant component G whose complement is an exponentially small fraction.
  - §7: G = T(R) is known "for the boxes [0,3]²×[0,2] and [0,4]³".
  - §8: "The question which is easiest to formulate is whether flips and trits make T(R) connected for R a box."
  - No infinite family of boxes with all sides ≥ 3 is known to be connected.
- Move set: a planar 2×3 alternating 6-cycle, or a "bent" 6-cycle inside a 2×2×2 cube that avoids two adjacent corners, always contains two parallel adjacent dominoes. Switching it is a composition of two flips. So the problem's move graph has the same components as the flip+trit graph. The code uses the problem's definition directly: every simple 4- or 6-cycle in the grid graph.

## Engine (`engine/`, Rust, no dependencies)

- **Encoding.** Cells are indexed i = x + L(y + Mz). A tiling is encoded as base-3 digits, one per domino in order of its lower cell (0:+x, 1:+y, 2:+z). Depth-first enumeration that always fills the lowest empty cell emits the keys in sorted order.
- **Components.** For each tiling, every alternating simple cycle of length 4 or 6 is switched. The neighbour is located by binary search, and union-find gives the components. Flip-only mode uses 4-cycles only.
- **Lemma mode.** `engine lemma L M H CUTS`: for every set S of top-floor cells with colour balance, it tiles the box minus S. It then checks that each move component contains a tiling with a cut at one of the listed heights c. A cut at c means no vertical domino joins floors c−1 and c.

### Validation against published data

| Run | Result | Published |
|---|---|---|
| `box 3 3 2 flips` | 229 tilings, components 227+1+1 | 229, three components (FKMS §3, Milet Ex. 3.5) |
| `box 3 3 2` | 1 component | connected by flips and trits (Milet) |
| `box 4 4 2 flips` | 32000 tilings, 31484 + 4×128 + 4×1 | identical (FKMS §3) |
| `box 7 3 2 flips` | 880163 tilings, 856617 + 2×8182 + 2×3565 + 2×9 + 2×7 + 4×5 | identical (Milet Table 3.2) |
| `box 7 3 2` | 1 component | connected (Milet Fig. 3.7) |

## Direct enumeration of boxes with all sides ≥ 3

| Box | Tilings | Components (moves 4,6) | Time |
|---|---|---|---|
| 3×3×4 | 117,805 | 1 | 1 s |
| 3×4×4 | 10,885,344 | 1 | 62 s |
| 3×3×6 | 64,647,289 | 1 | 315 s |

## Induction lemma

**Induction argument.** Fix the cross-section L×M and let B_N = [L]×[M]×[N]. Take a tiling T of B_N with N ≥ H.
1. Let S be the cells of floor H−1 covered by vertical dominoes going up to floor H.
2. The dominoes of T inside floors 0..H−1 tile exactly R_S = B_H \ S, and every move of R_S is a move of T.
3. Suppose every move component of R_S contains a tiling with a cut at some c with 1 ≤ c ≤ H−1, for every such S. Then T is connected to a tiling that splits as a tiling of B_c plus a tiling of a translate of B_{N−c}.
4. Strong induction on N, with base cases N < H checked directly, shows that the move graph of B_N is connected for every N.

**3×3 cross-section.** LM is odd, so N must be even and the cut is at c = 2.
- `lemma 3 3 3 2` fails: 28 of 126 top sets have components without a cut.
- `lemma 3 3 4 2` passes. All 126 colour-balanced top sets are tileable. That is 1,350,989 tilings in total, the largest region having 117,805. Every component contains a tiling with a cut at height 2.
- Base case N = 2: `box 3 3 2` is connected.

**Theorem (computer-assisted).** For every N, all domino tilings of the 3×3×N box are connected by flips and trits, equivalently by 4- and 6-cycle moves.

**3×4 cross-section.** LM is even, so cuts at any c are allowed.
- `lemma 3 4 2 1`: 372 failing sets.
- `lemma 3 4 3 1,2`: 2 failing sets, S = 101011110101 and 101110011101 (bit b is the cell b of the top floor). Each region has 11 tilings in a single component with no cut.
- `lemma 3 4 4 1,2,3` passes. All 924 top sets, 367,509,147 tilings in total (largest region 10,885,344), took 2465 s. Every component contains a cut tiling.
- Base cases, all connected: `box 3 4 1` (11 tilings), `box 3 4 2` (1845) and `box 3 4 3` (117,805).

**Theorem (computer-assisted).** For every N, all domino tilings of the 3×4×N box are connected by flips and trits.

**Independent check.** `verify_lemma.py` shares no code with the Rust engine. It represents tilings as sets of dominoes. It finds moves by re-matching the cells of every adjacent 2- or 3-domino group and keeping re-matchings whose symmetric difference is one cycle.
- `python -B verify_lemma.py 3 4 2 1 6` matches the Rust output: 922 sets, 48,892 tilings, 372 failing sets, the same labels.
- `python -B verify_lemma.py 3 3 4 2 6` reports 126 sets, 1,350,989 tilings and 0 failing sets (`verify_334.txt`), identical to Rust.

## Incremental window growth (`engine grow L M HMAX`)

W_h(S) is floors 0..h−1 minus S ⊆ floor h−1. F_h is the set of tilings of W_h(S) whose move component has no cut at any c in 1..h−1.

**Key fact.** Take a tiling t of W_{h+1}(S'), and let S2 be its crossings at h−1|h.
- If S2 = ∅, t has a cut at h.
- If the restriction of t to floors < h lies outside F_h[S2], t reaches a cut using moves inside the lower floors.
- Conversely, any tiling with a cut at c ≤ h meets one of these two conditions.

So a component is unresolved exactly when none of its members meets them. Every unresolved tiling of W_{h+1} extends a member of F_h by a filling of floor h, where each cell is either in a horizontal pair or leaves upward. F_{h+1} is computed by breadth-first search from these extensions only, stopping as soon as a resolved tiling is found.

**Induction.**
- If F_H = ∅, every B_N with N ≥ H reaches a cut and splits.
- B_N with N < H whose tilings all lie outside F_N also splits.
- Boxes listed as unresolved in the full box must be checked directly.

**Validation.** The results agree exactly with the brute-force lemma runs:
- 3×3: h = 3 gives 28 top sets and 1680 tilings; F_4 = ∅.
- 3×4: h = 2 gives 372 sets; h = 3 gives 2 sets with 22 tilings; F_4 = ∅.
- These runs take 1–2 s each.

- The parallel version (12 threads, no shared resolved cache, at most a few GB of memory) gives identical unresolved sets on 3×3 and 3×4.

### 4×4 cross-section

`engine grow 4 4 8`, 1395 s:

| h | Unresolved tilings | Top sets | In full box B_h | Starts | Tilings explored |
|---|---|---|---|---|---|
| 1 | 10,012 | 5,700 | (all) | | |
| 2 | 365,913 | 6,990 | 0 | 2,950,063 | 1,112,098,687 |
| 3 | 84,528 | 180 | 0 | 23,102,455 | 2,414,031,582 |
| 4 | 0 | 0 | 0 | 555,760 | 95,171,519 |

- The 6,990 top sets at h = 2 match the brute-force `lemma 4 4 2 1` count of failing sets.
- Base case N = 1: `box 4 4 1` has 36 tilings in one component. B_2, B_3 and B_4 have no unresolved tilings, so they split by induction.

**Theorem (computer-assisted).** For every N, all domino tilings of the 4×4×N box are connected by flips and trits. This contains the known 4×4×4 case (5,051,532,105 tilings).

**Base cases for the queued cross-sections.** All connected: `box 3 5 2` (14,320 tilings), `box 3 6 1` (41), `box 4 5 1` (95) and `box 3 7 2` (880,163).
