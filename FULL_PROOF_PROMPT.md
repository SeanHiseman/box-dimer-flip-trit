# Prompt: solve PC-4168 completely (connectivity of 3D box domino tilings under flips and trits)

## Problem

Let B = [L]×[M]×[N] be a box of unit cubes, with L, M, N ≥ 1 and LMN even. A domino tiling of B is a perfect matching of its grid graph. There are two moves:
- A **flip** switches an alternating 4-cycle: two parallel dominoes forming a 2×2×1 block are rotated.
- A **trit** switches an alternating non-planar 6-cycle inside a 2×2×2 cube: three dominoes in mutually orthogonal directions.

Planar 2×3 six-cycles and "bent" six-cycles are compositions of two flips. So the moves along all alternating cycles of length 4 or 6 generate the same components as flips together with trits.

**Question.** Is the flip+trit graph on the domino tilings of B connected for every box B?

A complete answer is one of the following:
- (a) A proof that it is connected for all L, M, N.
- (b) An explicit box together with two tilings that are provably in different components. The certificate must be a full enumeration of a component, or an invariant, and it must be machine-checkable.

## What is known

Sources:
- Freire–Klivans–Milet–Saldanha, arXiv 1702.00798.
- Milet thesis, arXiv 1503.04617.
- Saldanha, arXiv 2007.09500.
- Hartarsky–Lichev–Toninelli, arXiv 2304.10930.
- Klivans–Saldanha survey, arXiv 2507.22625, which states the question as Question 4.3.

Facts:
- Planar regions (N = 1) are connected by flips alone (Thurston, height functions).
- Duplex regions D×[0,2] are connected by flips and trits (Milet, Prop. 3.12). So every box with a side equal to 2 is connected.
- Flips alone are not enough. The twist is a flip invariant that trits change by ±1. Already 3×3×2 has 3 flip components.
- FKMS prove connectivity *after refinement*, meaning after subdividing each cube into 5×5×5 cubes. They leave boxes without refinement open.
- Saldanha proves a giant-component theorem for cylinders D×[0,N]: the complement of the giant component is an exponentially small fraction. The giant component is known to be everything only for [0,3]²×[0,2] and [0,4]³.
- HLT: every tiling of a box has at least one alternating cycle of length ≤ 6, so no tiling is completely frozen.

## Prior partial work (public)

The repo is https://github.com/SeanHiseman/box-dimer-flip-trit. Clone it first and read `README.md` and `log.md`. It contains:
- A computer-assisted proof that all **3×3×N, 3×4×N and 4×4×N** boxes are connected.
- A Rust engine (`engine box`, `engine lemma`, `engine grow`).
- An independent Python verifier.

The method, summarised:
- Fix the cross-section L×M. Let W_H(S) be the floors 0..H−1 minus a set S of top-floor cells, namely the cells whose dominoes leave the window upward.
- **Cut lemma (finite check).** Every move component of W_H(S) contains a tiling with a *cut* at some height 1 ≤ c ≤ H−1. A cut at c means no domino joins floors c−1 and c.
- Given the cut lemma, every tiling of B_N with N ≥ H reaches a tiling that splits as B_c ⊔ B_{N−c}, and strong induction on N finishes the proof.
- H = 4 works for 3×3, 3×4 and 4×4. H = 2 and H = 3 fail for these cross-sections.
- Data: for 4×4, the number of unresolved tilings by window height is 10,012, 365,913, 84,528 and 0. For 3×4 at H = 3 exactly two top sets fail, each with 11 tilings.
- No counterexample has appeared anywhere: 3×3×4, 3×4×4 (10.9M tilings) and 3×3×6 (64.6M) are each one component.
- One loose end: the 4×4 step at h = 3 relies on the `grow` implementation alone. A second independent check is still needed. Brute-force `engine lemma 4 4 3 1,2` should report 180 failing top sets and 84,528 tilings in failing components.

## Suggested route to a full proof

The partial work suggests a single uniform statement that would finish the problem:

> **Cut Lemma (general).** For every box B with all sides ≥ 3, every tiling of B is flip+trit-equivalent to a tiling that has a planar cut perpendicular to some axis. Better still, the cut lies within a bounded distance (for example ≤ 3) of a chosen face.

Lemma ⇒ theorem, by induction on volume:
- The pieces are smaller boxes, possibly with a side of 1 or 2. Sides 1 and 2 are covered by Thurston and Milet.
- You must also show that the set of cut tilings is connected. That means handling tilings cut at different positions and along different axes.
- Use a tiling with two compatible cuts as a bridge, and watch the colour/parity constraints. When the cross-section has odd area, cuts can only occur at even heights.
- Write this reduction out carefully. It is part of the proof.

Ideas for proving the Cut Lemma:
- Work locally near one face. Show that the dominoes crossing the plane between floors c−1 and c can be removed one region at a time.
- Possible tools: the flux/twist machinery of FKMS and Saldanha, the duplex result applied to two-floor slabs, and the HLT short-cycle argument.
- The computer data shows exactly which configurations obstruct H = 3 and which disappear at H = 4. Study the failing top sets in `log.md` and in the engine's FAIL output, and look for the mechanism.
- Check whether a window of height 4 works for *every* cross-section by an argument that is uniform in L and M. One option is a transfer or induction argument in the cross-section as well.
- The cross-sections 3×5, 3×6, 4×5 and 3×7 at H = 4 are untested. The runs were killed for lack of memory, and the 3×5 run at h = 3 needed more than an hour on 12 threads. They are useful as evidence and as test cases for any conjectured mechanism.

If a proof seems out of reach, search seriously for a counterexample:
- Look for tilings or components with no reachable cut, for example in 3×5×N, 5×5×N and 4×6×N, or on larger boxes using random sampling followed by a local exhaustive search.
- A component with no cut, in a box beyond the reach of induction, disproves the conjecture only if it is shown to be a *whole* component that misses some tiling. Certify that.

## Deliverables

1. A complete proof written as a paper-style document (Markdown or LaTeX), with every computer-assisted step reproducible from code in the repo, or a certified counterexample.
2. Independent verification of every computational claim: two implementations that share no code, or a proof checker.
3. Do not post anything publicly (GitHub issues, Physics Commons, arXiv, gists) without asking the user first. Pushing commits to the repo above is fine only if the user says so.
