# Flip–trit connectivity of 3D box domino tilings: the 3×3×N, 3×4×N and 4×4×N families

Open question: are all domino tilings (dimer configurations) of a box [L]×[M]×[N] connected by flips and trits, or equivalently by moves along alternating cycles of length 4 or 6?
- Freire–Klivans–Milet–Saldanha (arXiv 1702.00798) raise it in §10.
- Saldanha (arXiv 2007.09500) raises it in §8, calling it "the question which is easiest to formulate".
- The Klivans–Saldanha survey (arXiv 2507.22625) lists it as Question 4.3.

What was known before:
- Boxes with a side equal to 2 (Milet, arXiv 1503.04617).
- The single boxes [0,3]²×[0,2] and [0,4]³.
- No infinite family of boxes with all sides ≥ 3.

## Results (computer-assisted)

**Theorem.** For every N ≥ 1, the domino tilings of each of the following boxes are connected by flips and trits:
- 3×3×N (N even),
- 3×4×N,
- 4×4×N.

### Proof outline

Fix the cross-section L×M and a window height H. For a set S of top-floor cells, let W_H(S) be the region formed by floors 0..H−1 with the cells of S removed. S records the cells covered by vertical dominoes that leave the window upward.

**Lemma (checked by computer).** For every S, every move component of W_H(S) contains a tiling with a *cut* at some height 1 ≤ c ≤ H−1. A cut at c means no domino joins floors c−1 and c.

Proof of the theorem from the lemma:
1. Take a tiling of B_N with N ≥ H.
2. Moves inside the bottom window are moves of the whole tiling, so the tiling can be moved to one with a cut.
3. The tiling then splits into tilings of B_c and B_{N−c}.
4. Strong induction on N finishes the argument. The base cases are the boxes B_N with N < H, which are checked directly.

| Cross-section | Window H | Lemma check | Base cases (all connected) |
|---|---|---|---|
| 3×3 | 4 (cut at 2) | brute force over 126 sets, 1,350,989 tilings; independently re-checked in Python | 3×3×2 |
| 3×4 | 4 (cuts 1,2,3) | brute force over 924 sets, 367,509,147 tilings | 3×4×1, 3×4×2, 3×4×3 |
| 4×4 | 4 | incremental `grow`: the set of unresolved tilings F_h has 10,012, 365,913, 84,528 and 0 elements for h = 1..4 | 4×4×1 (B_2..B_4 have no unresolved tilings) |

Full details, the exact "resolved" criterion used by `grow`, and validation are in [`log.md`](log.md).

### Validation

The engine reproduces every published count exactly:
- 3×3×2: 229 tilings, 3 flip components.
- 4×4×2: 32,000 tilings, flip components 31,484 + 4×128 + 4×1.
- 7×3×2: 880,163 tilings and the 13 flip components of Milet's Table 3.2.
- With trits added, 3×3×2 and 7×3×2 are each connected.

The following boxes were enumerated directly and each forms one component:

| Box | Tilings |
|---|---|
| 3×3×4 | 117,805 |
| 3×4×4 | 10,885,344 |
| 3×3×6 | 64,647,289 |

### Caveats

- The 4×4 result rests on one implementation, `engine grow`. It agrees exactly with brute force on 3×3 and 3×4 at every height, and with brute force on the 4×4 h = 2 count (6,990 failing top sets). A second, independent check of the 4×4 h = 3 step has not yet been done. That check is either brute-force `engine lemma 4 4 3 1,2`, which should report 180 sets and 84,528 tilings, or a separate implementation.
- Runs for 3×5, 3×6, 4×5 and 3×7 were stopped for lack of memory: 3×5 finished h = 1, 2 and was stopped during h = 3; the others never started. Partial output is in `grow_runs.txt`.
- These results have not been peer reviewed.

## Reproducing

```
cd engine && cargo build --release        # Rust, no dependencies
target/release/engine box 3 3 2 flips     # validation runs
target/release/engine lemma 3 3 4 2       # 3x3 lemma (brute force)
target/release/engine lemma 3 4 4 1,2,3   # 3x4 lemma (~40 min, 12 threads)
target/release/engine grow 4 4 8          # 4x4 lemma (~25 min, 12 threads)
python -B verify_lemma.py 3 3 4 2 6       # independent Python check of the 3x3 lemma
```

## Files

- `engine/src/main.rs`: enumeration, move graph (union-find), `box`, `lemma` and `grow` modes.
- `verify_lemma.py`: independent verifier. It shares no code with the engine.
- `log.md`: work log containing every run, the literature notes and the proof details.
- `verify_334.txt` and `grow_runs.txt`: raw outputs.
- `FULL_PROOF_PROMPT.md`: self-contained brief for attempting the full problem (all boxes).

Produced with Claude Code (Claude Opus 5.5).
