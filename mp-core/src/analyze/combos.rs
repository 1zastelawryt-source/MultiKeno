//! Analizy kombinatoryczne: 02 (para), 03 (trójka), 07 (sortowanie par),
//! 08 (sortowanie trójek), 16 (czwórki), 17 (piątki), 19 (układy 6-10),
//! 18 (piramida).
//!
//! Rankingi zestawów: bitsety wystąpień (bit i = wystąpienie w i-tym
//! losowaniu) + rekurencyjna enumeracja kombinacji z inkrementalnym AND
//! prefiksów — pełny paralelizm, zerowa utrata dokładności.

use crate::model::{mask_of, Draw};
use rayon::prelude::*;

/// Statystyka wystąpień zestawu liczb (komplet w losowaniu).
#[derive(Debug, Clone)]
pub struct SetStats {
    pub nums: Vec<u8>,
    pub count: u32,
    pub max_gap: u32,
    pub current_gap: u32,
    pub max_series: u32,
    pub last_seen: Option<u32>, // indeks losowania
}

/// Statystyka jednego zestawu na podstawie pozycji.
pub fn set_stats(draws: &[Draw], nums: &[u8]) -> SetStats {
    let mask = mask_of(nums);
    let mut count = 0u32;
    let mut positions: Vec<u32> = Vec::new();
    for (i, d) in draws.iter().enumerate() {
        if d.mask & mask == mask {
            count += 1;
            positions.push(i as u32);
        }
    }
    let (max_gap, current_gap, max_series, last_seen) = stats_from_positions(&positions, draws.len() as u32);
    SetStats {
        nums: nums.to_vec(),
        count,
        max_gap,
        current_gap,
        max_series,
        last_seen,
    }
}

fn stats_from_positions(pos: &[u32], total: u32) -> (u32, u32, u32, Option<u32>) {
    if pos.is_empty() {
        return (0, total, 0, None);
    }
    let mut max_gap = 0u32;
    for w in pos.windows(2) {
        max_gap = max_gap.max(w[1] - w[0] - 1);
    }
    let mut max_series = 1u32;
    let mut cur = 1u32;
    for w in pos.windows(2) {
        if w[1] == w[0] + 1 {
            cur += 1;
            max_series = max_series.max(cur);
        } else {
            cur = 1;
        }
    }
    (max_gap, total - 1 - pos[pos.len() - 1], max_series, Some(pos[pos.len() - 1]))
}

/// Wystąpienia podanego zestawu (para/trójka/zestaw własny) — analiza 02/03/11:
/// lista losowań z kompletem, przerwy, serie + pełne statystyki.
pub fn occurrences(draws: &[Draw], nums: &[u8]) -> (Vec<u32>, SetStats) {
    let st = set_stats(draws, nums);
    let mask = mask_of(nums);
    let mut pos = Vec::new();
    for (i, d) in draws.iter().enumerate() {
        if d.mask & mask == mask {
            pos.push(i as u32);
        }
    }
    (pos, st)
}

/// Wystąpienia zestawu z kryterium "szukaj pomiędzy from_h..to_h trafień".
/// Zwraca: (statystyki zdarzeń, histogram trafień 0..=len(nums)).
/// Zdarzenie = losowanie, w którym zESTaw miał liczbę trafień w zakresie.
pub fn occurrences_between(
    draws: &[Draw],
    nums: &[u8],
    from_h: u32,
    to_h: u32,
) -> (SetStats, Vec<u32>) {
    let mask = mask_of(nums);
    let max_h = nums.len() as u32;
    let mut hist = vec![0u32; max_h as usize + 1];
    let mut pos: Vec<u32> = Vec::new();
    for (i, d) in draws.iter().enumerate() {
        let h = d.hits(mask);
        if h <= max_h {
            hist[h as usize] += 1;
        }
        if h >= from_h && h <= to_h {
            pos.push(i as u32);
        }
    }
    let count = pos.len() as u32;
    let mut max_gap = 0u32;
    for w in pos.windows(2) {
        max_gap = max_gap.max(w[1] - w[0] - 1);
    }
    let current_gap = match pos.last() {
        Some(&p) => draws.len() as u32 - 1 - p,
        None => draws.len() as u32,
    };
    let mut max_series = 0u32;
    let mut cur = 0u32;
    for w in pos.windows(2) {
        if w[1] == w[0] + 1 {
            cur += 1;
            max_series = max_series.max(cur);
        } else {
            cur = 0;
        }
    }
    if !pos.is_empty() {
        max_series = max_series.max(1);
    }
    let st = SetStats {
        nums: nums.to_vec(),
        count,
        max_gap,
        current_gap,
        max_series,
        last_seen: pos.last().copied(),
    };
    (st, hist)
}

/// Kryteria sortowania rankingów zestawów (analizy 07/08/16/17/19/20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetCriterion {
    Count,
    MaxGap,
    CurrentGap,
    /// max przerwa - bieżąca przerwa (jak w oryginale)
    MaxGapMinusCurrent,
    MaxSeries,
    LastSeen,
    FirstNum,
}

pub struct RankParams {
    pub universe: Vec<u8>,
    pub size: usize,
    pub criterion: SetCriterion,
    pub descending: bool,
    /// filtr: minimalna liczba wystąpień
    pub min_count: u32,
    /// limit wyników
    pub limit: usize,
}

/// Ranking wszystkich k-elementowych zestawów z universum.
///
/// Algorytm: bitsety wystąpień każdej liczby (bit i = wystąpienie w i-tym
/// losowaniu) + rekurencyjna enumeracja kombinacji z inkrementalnym AND
/// prefiksów. Koszt: ~1 AND (W słów u64) na węzeł drzewa prefiksów,
/// pełny paralelizm po pierwszej liczbie. Bez hashmap, bez utraty
/// dokładności (popcount = dokładna liczba losowań z kompletem).
///
/// Zabezpieczenie: szacowana liczba węzłów drzewa nie może przekraczać
/// NODE_LIMIT (inaczej zwracany jest znacznik nums=[255]).
pub fn rank_sets(draws: &[Draw], p: &RankParams) -> Vec<SetStats> {
    const NODE_LIMIT: u128 = 600_000_000;
    let m = p.universe.len();
    let k = p.size;
    if k == 0 || k > m {
        return Vec::new();
    }
    // szacowanie liczby węzłów: suma C(m,l) dla l=1..k
    let mut nodes = 0u128;
    for l in 1..=k {
        let mut c = 1u128;
        for i in 0..l {
            c = c * (m as u128 - i as u128) / (i + 1) as u128;
        }
        nodes += c;
        if nodes > NODE_LIMIT {
            return vec![SetStats {
                nums: vec![255],
                count: 0,
                max_gap: 0,
                current_gap: 0,
                max_series: 0,
                last_seen: None,
            }];
        }
    }

    let n_draws = draws.len();
    let words = (n_draws + 63) / 64;
    let mut universe = p.universe.clone();
    universe.sort();
    universe.dedup();

    // bitsety wystąpień per liczba (indeks 0..=max użytej liczby)
    let max_num = *universe.last().unwrap_or(&0) as usize;
    let mut occ = vec![vec![0u64; words]; max_num + 1];
    for (i, d) in draws.iter().enumerate() {
        let w = i / 64;
        let b = i % 64;
        let mut mm = d.mask;
        while mm != 0 {
            let n = (mm.trailing_zeros() + 1) as usize;
            if n <= max_num {
                occ[n][w] |= 1u64 << b;
            }
            mm &= mm - 1;
        }
    }

    let firsts: Vec<usize> = (0..universe.len()).collect();
    let results: Vec<Vec<SetStats>> = firsts
        .into_par_iter()
        .map(|first_idx| {
            let mut out = Vec::new();
            let mut nums: Vec<u8> = Vec::with_capacity(k);
            let mut prefix: Vec<Vec<u64>> = Vec::with_capacity(k + 1);
            nums.push(universe[first_idx]);
            prefix.push(occ[universe[first_idx] as usize].clone());
            recurse(&occ, &universe, k, first_idx, &mut nums, &mut prefix, &mut out, p.min_count, n_draws);
            out
        })
        .collect();

    let mut out: Vec<SetStats> = results.into_iter().flatten().collect();
    let refine_cap = p.limit.saturating_mul(4).min(200_000);
    let nref = out.len().min(refine_cap);
    refine_stats(&draws, &mut out[..nref]);
    sort_results(&mut out, p);
    out.truncate(p.limit);
    out
}

fn recurse(
    occ: &[Vec<u64>],
    universe: &[u8],
    k: usize,
    start_idx: usize,
    nums: &mut Vec<u8>,
    prefix: &mut Vec<Vec<u64>>,
    out: &mut Vec<SetStats>,
    min_count: u32,
    n_draws: usize,
) {
    let depth = nums.len();
    if depth == k {
        let m = prefix.last().unwrap();
        let mut count = 0u32;
        let mut last: Option<usize> = None;
        for (wi, &w) in m.iter().enumerate() {
            count += w.count_ones();
            if w != 0 {
                last = Some(wi * 64 + (64 - w.leading_zeros()) as usize - 1);
            }
        }
        if count >= min_count {
            let cur_gap = match last {
                Some(l) => (n_draws - 1 - l) as u32,
                None => n_draws as u32,
            };
            out.push(SetStats {
                nums: nums.clone(),
                count,
                max_gap: 0,
                current_gap: cur_gap,
                max_series: 0,
                last_seen: last.map(|l| l as u32),
            });
        }
        return;
    }
    for idx in (start_idx + 1)..universe.len() {
        if universe.len() - idx < k - depth {
            break;
        }
        let cur = &prefix[prefix.len() - 1];
        let combined: Vec<u64> = cur
            .iter()
            .zip(occ[universe[idx] as usize].iter())
            .map(|(x, y)| x & y)
            .collect();
        nums.push(universe[idx]);
        prefix.push(combined);
        recurse(occ, universe, k, idx, nums, prefix, out, min_count, n_draws);
        nums.pop();
        prefix.pop();
    }
}

/// Dokładne wyliczenie max przerwy i max serii wystąpień dla wierszy.
pub fn refine_stats(draws: &[Draw], rows: &mut [SetStats]) {
    rows.par_iter_mut().for_each(|s| {
        let mask = mask_of(&s.nums);
        let mut prev: Option<usize> = None;
        let mut mg = 0u32;
        let mut ms = 0u32;
        let mut cur = 0u32;
        for (i, d) in draws.iter().enumerate() {
            if d.mask & mask == mask {
                if let Some(pp) = prev {
                    mg = mg.max((i - pp - 1) as u32);
                }
                cur += 1;
                ms = ms.max(cur);
                prev = Some(i);
            } else {
                cur = 0;
            }
        }
        s.max_gap = mg;
        s.max_series = ms;
    });
}

/// Wylicza dokładne przerwy (max gap) dla top-N wyników — doprecyzowanie
/// po szybkim rankingu (tylko dla pokazywanych wierszy).
pub fn refine_max_gaps(draws: &[Draw], rows: &mut [SetStats]) {
    refine_stats(draws, rows);
}

/// Wylicza wszystkie k-podzbiory maski (limit bitów <= 80).
/// Iteracyjny, bez rekursji — maska jako indeks kombinacji.
pub fn enumerate_subsets(mask: u128, k: u32, mut f: impl FnMut(u128)) {
    let bits: Vec<u32> = {
        let mut v = Vec::with_capacity(20);
        let mut m = mask;
        while m != 0 {
            v.push(m.trailing_zeros());
            m &= m - 1;
        }
        v
    };
    if bits.len() < k as usize {
        return;
    }
    let n = bits.len();
    let mut idx: Vec<usize> = (0..k as usize).collect();
    loop {
        let mut sm = 0u128;
        for &i in &idx {
            sm |= 1u128 << bits[i];
        }
        f(sm);
        // następna kombinacja
        let mut i = k as usize;
        loop {
            if i == 0 {
                return;
            }
            i -= 1;
            if idx[i] != i + n - k as usize {
                break;
            }
        }
        idx[i] += 1;
        for j in i + 1..k as usize {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

pub fn sort_results(v: &mut [SetStats], p: &RankParams) {
    v.sort_by(|a, b| {
        let key = |s: &SetStats| match p.criterion {
            SetCriterion::Count => s.count as i64,
            SetCriterion::MaxGap => s.max_gap as i64,
            SetCriterion::CurrentGap => s.current_gap as i64,
            SetCriterion::MaxGapMinusCurrent => s.max_gap as i64 - s.current_gap as i64,
            SetCriterion::MaxSeries => s.max_series as i64,
            SetCriterion::LastSeen => s.last_seen.unwrap_or(u32::MAX) as i64,
            SetCriterion::FirstNum => s.nums.first().copied().unwrap_or(0) as i64,
        };
        let (ka, kb) = (key(a), key(b));
        if p.descending {
            kb.cmp(&ka)
        } else {
            ka.cmp(&kb)
        }
        .then_with(|| a.nums.cmp(&b.nums))
    });
}

/// Analiza 18: piramida — rozszerzanie zbioru o liczbę najczęściej
/// współwystępującą z aktualnym zbiorem (liczoną per losowanie z kompletem
/// częściowym zbioru). Zwraca kolejne poziomy.
pub struct PyramidRow {
    pub nums: Vec<u8>,
    /// liczba losowań zawierających cały zbiór
    pub count: u32,
    /// liczba losowań zawierających co najmniej 1 liczbę zbioru (kontekst)
    pub count_any: u32,
}

pub fn pyramid(draws: &[Draw], seeds: &[u8], max_num: u8, target_size: usize) -> Vec<PyramidRow> {
    let mut cur: Vec<u8> = seeds.to_vec();
    cur.sort();
    cur.dedup();
    let mut out = Vec::new();
    let mut in_set = vec![false; max_num as usize + 1];
    for &n in &cur {
        if (n as usize) < in_set.len() {
            in_set[n as usize] = true;
        }
    }
    loop {
        let mask = mask_of(&cur);
        let mut count = 0u32;
        let mut count_any = 0u32;
        for d in draws {
            let h = d.hits(mask);
            if h as usize == cur.len() {
                count += 1;
            }
            if h > 0 {
                count_any += 1;
            }
        }
        out.push(PyramidRow { nums: cur.clone(), count, count_any });
        if cur.len() >= target_size {
            break;
        }
        // kandydaci: wszystkie liczby poza zbiorem; wybierz tę, która maksymalizuje
        // nowe wystąpienia kompletu (liczba losowań z kompletem poszerzonym)
        let mut best: Option<(u32, u8)> = None;
        for cand in 1..=max_num {
            if cand as usize >= in_set.len() || in_set[cand as usize] {
                continue;
            }
            let cm = mask | mask_of(&[cand]);
            let mut c = 0u32;
            for d in draws {
                if d.mask & cm == cm {
                    c += 1;
                }
            }
            if best.map(|(bc, _)| c > bc).unwrap_or(true) {
                best = Some((c, cand));
            }
        }
        match best {
            Some((_, cand)) => {
                cur.push(cand);
                cur.sort();
                if (cand as usize) < in_set.len() {
                    in_set[cand as usize] = true;
                }
            }
            None => break,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(no: u32, nums: &[u8]) -> Draw {
        Draw::new(no, String::new(), nums.to_vec(), None)
    }

    #[test]
    fn pair_occurrences() {
        let draws = vec![d(1, &[1, 2]), d(2, &[1, 3]), d(3, &[2, 3]), d(4, &[1, 2])];
        let (pos, st) = occurrences(&draws, &[1, 2]);
        assert_eq!(pos, vec![0, 3]);
        assert_eq!(st.count, 2);
        assert_eq!(st.max_gap, 2);
        assert_eq!(st.current_gap, 0);
    }

    #[test]
    fn occurrences_between_test() {
        let draws = vec![d(1, &[1, 2]), d(2, &[1]), d(3, &[1, 2]), d(4, &[9, 9])];
        let (st, hist) = occurrences_between(&draws, &[1, 2], 2, 2);
        assert_eq!(st.count, 2);
        assert_eq!(hist, vec![1, 1, 2]);
        assert_eq!(st.max_gap, 1);
        assert_eq!(st.current_gap, 1); // ostatnie zdarzenie na poz. 2 z 4 losowań
        // szukaj 1-2: losowania z min. 1 trafieniem
        let (st2, _) = occurrences_between(&draws, &[1, 2], 1, 2);
        assert_eq!(st2.count, 3);
    }

    #[test]
    fn rank_pairs_counts() {
        let mut draws = Vec::new();
        for i in 0..10 {
            draws.push(d(i, &[1, 2, if i < 5 { 3 } else { 4 }]));
        }
        let p = RankParams {
            universe: vec![1, 2, 3, 4],
            size: 2,
            criterion: SetCriterion::Count,
            descending: true,
            min_count: 1,
            limit: 10,
        };
        let r = rank_sets(&draws, &p);
        assert_eq!(r[0].nums, vec![1, 2]);
        assert_eq!(r[0].count, 10);
        assert!(r.iter().any(|s| s.nums == vec![1, 3] && s.count == 5));
    }

    #[test]
    fn subsets_enumerated() {
        let mut n = 0;
        enumerate_subsets(0b111, 2, |_| n += 1);
        assert_eq!(n, 3);
        let mut m = Vec::new();
        enumerate_subsets(0b1011, 3, |s| m.push(s));
        assert_eq!(m, vec![0b1011]);
    }

    #[test]
    fn pyramid_grows() {
        let draws = vec![d(1, &[1, 2]), d(2, &[1, 2, 5]), d(3, &[1, 2])];
        let rows = pyramid(&draws, &[1], 6, 3);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2].nums.len(), 3);
        assert_eq!(rows[2].count, 1);
    }
}
