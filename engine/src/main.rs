// Connectivity of domino tilings (perfect matchings) of 3D box regions under
// moves along alternating simple cycles of length 4 (flips) or 6.
//
// A tiling is encoded by scanning cells in increasing index order
// (index = x + L*(y + M*z)); each cell that is the lower endpoint of its
// domino contributes one base-3 digit (0:+x, 1:+y, 2:+z). Depth-first
// enumeration that always covers the lowest uncovered cell emits these keys
// in increasing numeric order, so the key list is sorted without a sort.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;

struct Region {
    l: usize,
    m: usize,
    h: usize,
    present: Vec<bool>,
    n: usize,
    k: usize, // number of dominoes
    step: [usize; 3],
}

impl Region {
    fn new(l: usize, m: usize, h: usize, removed: &[usize]) -> Region {
        let n = l * m * h;
        let mut present = vec![true; n];
        for &c in removed {
            present[c] = false;
        }
        let cnt = present.iter().filter(|&&b| b).count();
        Region { l, m, h, present, n, k: cnt / 2, step: [1, l, l * m] }
    }
    fn coords(&self, i: usize) -> (usize, usize, usize) {
        (i % self.l, (i / self.l) % self.m, i / (self.l * self.m))
    }
    // neighbour in positive direction d, if inside the region
    fn up(&self, i: usize, d: usize) -> Option<usize> {
        let (x, y, z) = self.coords(i);
        let ok = match d {
            0 => x + 1 < self.l,
            1 => y + 1 < self.m,
            _ => z + 1 < self.h,
        };
        if ok && self.present[i + self.step[d]] { Some(i + self.step[d]) } else { None }
    }
    fn neighbours(&self, i: usize) -> Vec<usize> {
        let (x, y, z) = self.coords(i);
        let mut v = Vec::new();
        for d in 0..3 {
            if let Some(j) = self.up(i, d) {
                v.push(j);
            }
        }
        if x > 0 && self.present[i - 1] { v.push(i - 1); }
        if y > 0 && self.present[i - self.l] { v.push(i - self.l); }
        if z > 0 && self.present[i - self.l * self.m] { v.push(i - self.l * self.m); }
        v
    }
    // colour balance is necessary for a tiling
    fn balanced(&self) -> bool {
        let mut s: i64 = 0;
        for i in 0..self.n {
            if self.present[i] {
                let (x, y, z) = self.coords(i);
                s += if (x + y + z) % 2 == 0 { 1 } else { -1 };
            }
        }
        s == 0
    }
}

fn enumerate(r: &Region) -> Vec<u64> {
    let mut out = Vec::new();
    let mut covered: Vec<bool> = r.present.iter().map(|&p| !p).collect();
    fn rec(r: &Region, covered: &mut Vec<bool>, pos: usize, key: u64, out: &mut Vec<u64>) {
        let mut i = pos;
        while i < r.n && covered[i] {
            i += 1;
        }
        if i == r.n {
            out.push(key);
            return;
        }
        for d in 0..3 {
            if let Some(j) = r.up(i, d) {
                if !covered[j] {
                    covered[i] = true;
                    covered[j] = true;
                    rec(r, covered, i + 1, key * 3 + d as u64, out);
                    covered[i] = false;
                    covered[j] = false;
                }
            }
        }
    }
    rec(r, &mut covered, 0, 0, &mut out);
    out
}

fn decode(r: &Region, key: u64, p: &mut Vec<usize>, digits: &mut Vec<u8>) {
    digits.clear();
    let mut x = key;
    for _ in 0..r.k {
        digits.push((x % 3) as u8);
        x /= 3;
    }
    let mut t = r.k; // digits are reversed: most significant last
    for i in 0..r.n {
        p[i] = usize::MAX;
    }
    for i in 0..r.n {
        if !r.present[i] || p[i] != usize::MAX {
            continue;
        }
        t -= 1;
        let j = i + r.step[digits[t] as usize];
        p[i] = j;
        p[j] = i;
    }
}

fn encode(r: &Region, p: &[usize]) -> u64 {
    let mut key = 0u64;
    for i in 0..r.n {
        if r.present[i] && p[i] > i {
            let d = p[i] - i;
            let digit = if d == r.step[0] { 0 } else if d == r.step[1] { 1 } else { 2 };
            key = key * 3 + digit;
        }
    }
    key
}

// All simple cycles of length 4 or 6 (or only 4 when flips_only).
fn cycles(r: &Region, flips_only: bool) -> Vec<Vec<usize>> {
    let maxlen = if flips_only { 4 } else { 6 };
    let nb: Vec<Vec<usize>> = (0..r.n).map(|i| if r.present[i] { r.neighbours(i) } else { vec![] }).collect();
    let mut out = Vec::new();
    for s in 0..r.n {
        if !r.present[s] {
            continue;
        }
        let mut path = vec![s];
        fn rec(nb: &Vec<Vec<usize>>, s: usize, path: &mut Vec<usize>, maxlen: usize, out: &mut Vec<Vec<usize>>) {
            let last = *path.last().unwrap();
            for &w in &nb[last] {
                if w == s && (path.len() == 4 || path.len() == 6) && path[1] < path[path.len() - 1] {
                    out.push(path.clone());
                }
                if w > s && path.len() < maxlen && !path.contains(&w) {
                    path.push(w);
                    rec(nb, s, path, maxlen, out);
                    path.pop();
                }
            }
        }
        rec(&nb, s, &mut path, maxlen, &mut out);
    }
    out
}

// Neighbouring tilings of p via alternating cycles; calls f(new_key).
fn moves<F: FnMut(u64)>(r: &Region, cyc: &[Vec<usize>], p: &mut Vec<usize>, mut f: F) {
    for c in cyc {
        let k = c.len();
        for shift in 0..2 {
            // matched pairs (c[shift+2i], c[shift+2i+1])
            let mut ok = true;
            for i in 0..k / 2 {
                let a = c[(shift + 2 * i) % k];
                let b = c[(shift + 2 * i + 1) % k];
                if p[a] != b {
                    ok = false;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let saved: Vec<usize> = c.iter().map(|&v| p[v]).collect();
            for i in 0..k / 2 {
                let a = c[(shift + 2 * i + 1) % k];
                let b = c[(shift + 2 * i + 2) % k];
                p[a] = b;
                p[b] = a;
            }
            f(encode(r, p));
            for (idx, &v) in c.iter().enumerate() {
                p[v] = saved[idx];
            }
        }
    }
}

fn find(par: &mut [u32], mut x: u32) -> u32 {
    while par[x as usize] != x {
        let g = par[par[x as usize] as usize];
        par[x as usize] = g;
        x = g;
    }
    x
}

struct Result {
    count: usize,
    sizes: BTreeMap<usize, usize>, // component size -> multiplicity
    bad_components: usize,         // components with no tiling having an allowed cut
    bad_tilings: usize,
    good_tilings: usize,
}

// cut at height c: no vertical domino joins floors c-1 and c
fn cut_mask(r: &Region, p: &[usize]) -> u64 {
    let lm = r.l * r.m;
    let mut mask = 0u64;
    for c in 1..r.h {
        let mut clean = true;
        for i in (c - 1) * lm..c * lm {
            if r.present[i] && p[i] == i + lm {
                clean = false;
                break;
            }
        }
        if clean {
            mask |= 1 << c;
        }
    }
    mask
}

fn analyse(r: &Region, flips_only: bool, cuts: u64, threads: usize) -> Result {
    let keys = enumerate(r);
    let n = keys.len();
    let cyc = cycles(r, flips_only);
    let mut par: Vec<u32> = (0..n as u32).collect();
    let mut good = vec![false; n];
    let batch = 1 << 20;
    let mut start = 0;
    while start < n {
        let end = (start + batch).min(n);
        let chunk = (end - start + threads - 1) / threads;
        let results: Vec<(Vec<(u32, u32)>, Vec<(u32, bool)>)> = std::thread::scope(|sc| {
            let mut hs = Vec::new();
            for t in 0..threads {
                let a = start + t * chunk;
                let b = (a + chunk).min(end);
                let keys = &keys;
                let cyc = &cyc;
                hs.push(sc.spawn(move || {
                    let mut edges = Vec::new();
                    let mut flags = Vec::new();
                    let mut p = vec![usize::MAX; r.n];
                    let mut digits = Vec::new();
                    for i in a..b.max(a) {
                        decode(r, keys[i], &mut p, &mut digits);
                        debug_assert_eq!(encode(r, &p), keys[i]);
                        if cuts != 0 && cut_mask(r, &p) & cuts != 0 {
                            flags.push((i as u32, true));
                        }
                        moves(r, cyc, &mut p, |k2| {
                            let j = keys.binary_search(&k2).expect("move left the tiling set");
                            if j > i {
                                edges.push((i as u32, j as u32));
                            }
                        });
                    }
                    (edges, flags)
                }));
            }
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (edges, flags) in results {
            for (a, b) in edges {
                let ra = find(&mut par, a);
                let rb = find(&mut par, b);
                if ra != rb {
                    par[ra.max(rb) as usize] = ra.min(rb);
                }
            }
            for (i, g) in flags {
                good[i as usize] = g;
            }
        }
        start = end;
    }
    let mut size = vec![0usize; n];
    let mut comp_good = vec![false; n];
    for i in 0..n {
        let root = find(&mut par, i as u32) as usize;
        size[root] += 1;
        if good[i] {
            comp_good[root] = true;
        }
    }
    let mut sizes = BTreeMap::new();
    let (mut bad, mut bad_t) = (0, 0);
    for i in 0..n {
        if par[i] as usize == i {
            *sizes.entry(size[i]).or_insert(0) += 1;
            if cuts != 0 && !comp_good[i] {
                bad += 1;
                bad_t += size[i];
            }
        }
    }
    Result { count: n, sizes, bad_components: bad, bad_tilings: bad_t, good_tilings: good.iter().filter(|&&g| g).count() }
}

fn fmt_sizes(s: &BTreeMap<usize, usize>) -> String {
    s.iter().rev().map(|(sz, m)| format!("{}x{}", m, sz)).collect::<Vec<_>>().join(" ")
}


// ---------------------------------------------------------------------------
// Incremental window growth.
//
// W_h(S) = floors 0..h-1 of the L x M cross-section, minus the set S of
// floor-(h-1) cells (those covered by vertical dominoes leaving upward).
// A tiling of W_h(S) is "resolved" if its move component inside W_h(S)
// contains a tiling with a cut at some height 1 <= c <= h-1. F_h is the set of
// unresolved (S, tiling) pairs. A tiling t of W_{h+1}(S') is resolved whenever
// its restriction to floors < h (a tiling of W_h(S2), S2 = its crossings at
// h-1|h) is resolved, or S2 is empty (a cut at h). Every other tiling extends
// some member of F_h, so F_{h+1} is found by a search started only from such
// extensions, stopping as soon as a resolved tiling is reached.

fn bits_to_cells(mask: u32, base: usize, lm: usize) -> Vec<usize> {
    (0..lm).filter(|b| mask >> b & 1 == 1).map(|b| base + b).collect()
}

fn fill_floor(l: usize, lm: usize, top: usize, b: usize, p: &mut Vec<usize>, up: u32, out: &mut Vec<(u32, Vec<usize>)>) {
    // each free floor-h cell pairs with a +x / +y neighbour or leaves upward
    let mut b = b;
    while b < lm && p[top + b] != usize::MAX { b += 1; }
    if b == lm {
        let mut q = p.clone();
        for c in 0..lm { if up >> c & 1 == 1 { q[top + c] = usize::MAX; } }
        out.push((up, q));
        return;
    }
    let c = top + b;
    let (x, y) = (b % l, b / l);
    let m = lm / l;
    p[c] = usize::MAX - 1;
    fill_floor(l, lm, top, b + 1, p, up | 1 << b, out);
    p[c] = usize::MAX;
    if x + 1 < l && p[c + 1] == usize::MAX {
        p[c] = c + 1; p[c + 1] = c;
        fill_floor(l, lm, top, b + 1, p, up, out);
        p[c] = usize::MAX; p[c + 1] = usize::MAX;
    }
    if y + 1 < m && p[c + l] == usize::MAX {
        p[c] = c + l; p[c + l] = c;
        fill_floor(l, lm, top, b + 1, p, up, out);
        p[c] = usize::MAX; p[c + l] = usize::MAX;
    }
}

fn grow(l: usize, m: usize, hmax: usize, threads: usize) {
    let lm = l * m;
    let mut f: HashMap<u32, HashSet<u64>> = HashMap::new();
    for s in 0u32..(1u32 << lm) {
        let r = Region::new(l, m, 1, &bits_to_cells(s, 0, lm));
        if !r.balanced() { continue; }
        let keys = enumerate(&r);
        if !keys.is_empty() { f.insert(s, keys.into_iter().collect()); }
    }
    let total: usize = f.values().map(|v| v.len()).sum();
    println!("h=1: {} unresolved tilings over {} top sets", total, f.len());
    for h in 1..hmax {
        let full = Region::new(l, m, h + 1, &[]);
        let cyc_all = cycles(&full, false);
        let top = h * lm;
        let n1 = (h + 1) * lm;
        let cyc_mask: Vec<u32> = cyc_all.iter().map(|c| {
            c.iter().filter(|&&v| v >= top).fold(0u32, |a, &v| a | 1 << (v - top))
        }).collect();
        let items: Vec<(u32, u64)> = f.iter().flat_map(|(&s, fs)| fs.iter().map(move |&k| (s, k))).collect();
        let chunk = (items.len() + threads - 1) / threads;
        let fref = &f;
        let outs: Vec<(HashMap<u32, HashSet<u64>>, usize, usize, usize)> = std::thread::scope(|sc| {
            let mut hs = Vec::new();
            for t in 0..threads {
                let lo = (t * chunk).min(items.len());
                let hi = ((t + 1) * chunk).min(items.len());
                let part = &items[lo..hi];
                let cyc_all = &cyc_all;
                let cyc_mask = &cyc_mask;
                hs.push(sc.spawn(move || {
                    let mut unres: HashMap<u32, HashSet<u64>> = HashMap::new();
                    let mut regions_n: HashMap<u32, (Region, Vec<Vec<usize>>)> = HashMap::new();
                    let (mut starts, mut searched, mut explored) = (0usize, 0usize, 0usize);
                    let mut cur_s = u32::MAX;
                    let mut rh = Region::new(l, m, h, &[]);
                    let mut ph = Vec::new();
                    let mut digits = Vec::new();
                    for &(s, key) in part {
                        if s != cur_s {
                            rh = Region::new(l, m, h, &bits_to_cells(s, (h - 1) * lm, lm));
                            ph = vec![usize::MAX; rh.n];
                            cur_s = s;
                        }
                        decode(&rh, key, &mut ph, &mut digits);
                        let mut p = vec![usize::MAX; n1];
                        p[..rh.n].copy_from_slice(&ph);
                        for b in 0..lm {
                            if s >> b & 1 == 1 {
                                let c = (h - 1) * lm + b;
                                p[c] = c + lm;
                                p[c + lm] = c;
                            }
                        }
                        let mut fills = Vec::new();
                        fill_floor(l, lm, top, 0, &mut p, 0, &mut fills);
                        for (sp, q) in fills {
                            starts += 1;
                            let (rn, cyc) = regions_n.entry(sp).or_insert_with(|| {
                                let r = Region::new(l, m, h + 1, &bits_to_cells(sp, top, lm));
                                let c: Vec<Vec<usize>> = cyc_all.iter().zip(cyc_mask.iter())
                                    .filter(|(_, mk)| **mk & sp == 0).map(|(c, _)| c.clone()).collect();
                                (r, c)
                            });
                            let start = encode(rn, &q);
                            let us = unres.entry(sp).or_default();
                            if us.contains(&start) { continue; }
                            searched += 1;
                            let mut seen: HashSet<u64> = HashSet::new();
                            let mut queue = std::collections::VecDeque::new();
                            seen.insert(start);
                            queue.push_back(start);
                            let mut pp = vec![usize::MAX; rn.n];
                            let mut dg = Vec::new();
                            let mut found = false;
                            while let Some(k) = queue.pop_front() {
                                decode(rn, k, &mut pp, &mut dg);
                                let mut s2 = 0u32;
                                let mut rk = 0u64;
                                for i in 0..top {
                                    if pp[i] > i {
                                        if i >= top - lm && pp[i] == i + lm { s2 |= 1 << (i - (top - lm)); continue; }
                                        let d = pp[i] - i;
                                        rk = rk * 3 + if d == 1 { 0 } else if d == l { 1 } else { 2 };
                                    }
                                }
                                if s2 == 0 || !fref.get(&s2).map_or(false, |fs2| fs2.contains(&rk)) { found = true; break; }
                                let mut nbrs = Vec::new();
                                moves(rn, cyc, &mut pp, |k2| nbrs.push(k2));
                                for k2 in nbrs {
                                    if seen.insert(k2) { queue.push_back(k2); }
                                }
                            }
                            explored += seen.len();
                            if !found { us.extend(seen); }
                        }
                    }
                    (unres, starts, searched, explored)
                }));
            }
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut newf: HashMap<u32, HashSet<u64>> = HashMap::new();
        let (mut starts, mut searched, mut explored) = (0, 0, 0);
        for (u, a, b, c) in outs {
            starts += a; searched += b; explored += c;
            for (sp, set) in u { if !set.is_empty() { newf.entry(sp).or_default().extend(set); } }
        }
        let total: usize = newf.values().map(|v| v.len()).sum();
        let boxes = newf.get(&0).map_or(0, |v| v.len());
        println!("h={}: {} unresolved tilings over {} top sets ({} in the full box B_{}); {} starts, {} searches, {} tilings explored",
            h + 1, total, newf.len(), boxes, h + 1, starts, searched, explored);
        f = newf;
        if f.is_empty() { println!("F_{} is empty: lemma holds with window height {}", h + 1, h + 1); break; }
    }
}

fn main() {
    let a: Vec<String> = env::args().collect();
    let threads = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4);
    let flips_only = a.iter().any(|s| s == "flips");
    let num = |i: usize| a[i].parse::<usize>().unwrap();
    match a[1].as_str() {
        // engine box L M N [flips]
        "box" => {
            let r = Region::new(num(2), num(3), num(4), &[]);
            let res = analyse(&r, flips_only, 0, threads);
            let comps: usize = res.sizes.values().sum();
            println!("box {}x{}x{} moves={} tilings={} components={} sizes: {}",
                r.l, r.m, r.h, if flips_only { "4" } else { "4,6" }, res.count, comps, fmt_sizes(&res.sizes));
        }
        // engine lemma L M H CUTS [flips]
        // For every set S of top-floor cells (dominoes leaving upward), check that
        // every move-component of tilings of the box minus S contains a tiling
        // with a cut at one of the listed heights (comma separated, 1..H-1).
        "lemma" => {
            let (l, m, h) = (num(2), num(3), num(4));
            let cuts: u64 = a[5].split(',').map(|c| 1u64 << c.parse::<u64>().unwrap()).fold(0, |x, y| x | y);
            let lm = l * m;
            let top: Vec<usize> = ((h - 1) * lm..h * lm).collect();
            let (mut checked, mut total, mut maxc, mut failures, mut badt) = (0usize, 0usize, 0usize, 0usize, 0usize);
            for s in 0u64..(1u64 << lm) {
                let removed: Vec<usize> = (0..lm).filter(|b| s >> b & 1 == 1).map(|b| top[b]).collect();
                let r = Region::new(l, m, h, &removed);
                if !r.balanced() {
                    continue;
                }
                let res = analyse(&r, flips_only, cuts, threads);
                if res.count == 0 {
                    continue;
                }
                checked += 1;
                total += res.count;
                maxc = maxc.max(res.count);
                if res.bad_components > 0 {
                    failures += 1;
                    badt += res.bad_tilings;
                    let comps: usize = res.sizes.values().sum();
                    println!("FAIL S={:0width$b} tilings={} components={} bad={} cut_tilings={} sizes: {}",
                        s, res.count, comps, res.bad_components, res.good_tilings, fmt_sizes(&res.sizes), width = lm);
                }
            }
            println!("lemma {}x{}x{} cuts={} moves={}: {} tileable top sets, {} tilings in total (max {}), {} failing sets, {} tilings in failing components",
                l, m, h, a[5], if flips_only { "4" } else { "4,6" }, checked, total, maxc, failures, badt);
        }
        // engine grow L M HMAX
        "grow" => grow(num(2), num(3), num(4), threads),
        _ => eprintln!("usage: engine box L M N [flips] | engine lemma L M H CUTS [flips]"),
    }
}
