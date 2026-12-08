//! Analizy zestawów własnych: 09 (system 3-skreśleniowy — 16 piątek),
//! 10 (dziesiątka i pewniaki), 11 (testowanie zestawu, szukaj pomiędzy),
//! 13 (najlepsza metoda typowania), 15 (trendy zestawu), 20 (sortowanie
//! wielu zestawów wg kryteriów).

use super::combos::{set_stats, SetCriterion, SetStats};
use crate::model::{mask_of, Draw};
use rayon::prelude::*;

/// Analiza 09: skuteczność 16 własnych piątek (system 3-skreśleniowy).
/// Dla każdego losowania: trafienia każdej piątki; zliczenia 0..5.
pub struct Sys3Result {
    pub sets: Vec<SetStats>,
    /// histogram trafień: indeks 0..=5 -> liczba (zakład, losowanie) par
    pub hit_hist: Vec<u32>,
    /// dla każdego losowania z co najmniej 1 piątką >= 3 trafień: (nr, best_hits)
    pub good_draws: Vec<(u32, u32)>,
}

pub fn system3(draws: &[Draw], sets: &[Vec<u8>]) -> Sys3Result {
    let stats: Vec<SetStats> = sets.iter().map(|s| set_stats(draws, s)).collect();
    let mut hit_hist = vec![0u32; 6];
    let mut good_draws = Vec::new();
    for d in draws {
        let mut best = 0u32;
        for s in sets {
            let h = d.hits(mask_of(s));
            if h <= 5 {
                hit_hist[h as usize] += 1;
            }
            best = best.max(h);
        }
        if best >= 3 {
            good_draws.push((d.no, best));
        }
    }
    Sys3Result { sets: stats, hit_hist, good_draws }
}

/// Analiza 10: dziesiątka na następne losowanie + dawne pewniaki.
/// - test dziesiątki: rozkład trafień 0..10 w historii, serie trafień >= k
/// - pewniaki: liczby o najdłuższej aktualnej przerwie (od ostatniego
///   wystąpienia), czyli "oczekiwane"
pub struct TensResult {
    pub hist: Vec<u32>, // 0..=10
    pub avg_hits: f64,
    pub best_draw: Option<(u32, u32)>,
    /// (liczba, aktualna przerwa, wystąpienia)
    pub pewniaki: Vec<(u8, u32, u32)>,
}

pub fn tens_and_certs(draws: &[Draw], tens: &[u8], max_num: u8, _min_hits: u32) -> TensResult {
    let mask = mask_of(tens);
    let mut hist = vec![0u32; 11];
    let mut total = 0u64;
    let mut best_draw = None;
    for d in draws {
        let h = d.hits(mask);
        if h <= 10 {
            hist[h as usize] += 1;
        }
        total += h as u64;
        match best_draw {
            Some((_, bh)) if bh >= h => {}
            _ => best_draw = Some((d.no, h)),
        }
    }
    let avg_hits = if draws.is_empty() { 0.0 } else { total as f64 / draws.len() as f64 };

    // pewniaki: przerwy
    let mut pewniaki: Vec<(u8, u32, u32)> = (1..=max_num)
        .into_par_iter()
        .map(|n| {
            let m = mask_of(&[n]);
            let mut last: Option<usize> = None;
            let mut count = 0u32;
            for (i, d) in draws.iter().enumerate() {
                if d.mask & m != 0 {
                    count += 1;
                    last = Some(i);
                }
            }
            let gap = match last {
                Some(l) => (draws.len() - 1 - l) as u32,
                None => draws.len() as u32,
            };
            (n, gap, count)
        })
        .collect();
    pewniaki.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)));
    TensResult { hist, avg_hits, best_draw, pewniaki }
}

/// Analiza 11: testowanie zestawu z kryterium "szukaj pomiędzy a..b trafień".
/// Zwraca pozycje losowań spełniających kryterium + statystyki tych zdarzeń.
pub struct SetTestResult {
    pub nums: Vec<u8>,
    pub from_hits: u32,
    pub to_hits: u32,
    /// pozycje (indeksy 0-based) losowań spełniających kryterium
    pub positions: Vec<u32>,
    pub events: u32,
    pub max_gap: u32,
    pub current_gap: u32,
    pub max_series: u32,
    /// pełny histogram trafień 0..=len(nums)
    pub hit_hist: Vec<u32>,
}

pub fn test_set(draws: &[Draw], nums: &[u8], from_hits: u32, to_hits: u32) -> SetTestResult {
    let mask = mask_of(nums);
    let max_h = nums.len() as u32;
    let mut hit_hist = vec![0u32; max_h as usize + 1];
    let mut positions = Vec::new();
    for (i, d) in draws.iter().enumerate() {
        let h = d.hits(mask);
        if h <= max_h {
            hit_hist[h as usize] += 1;
        }
        if h >= from_hits && h <= to_hits {
            positions.push(i as u32);
        }
    }
    let events = positions.len() as u32;
    let mut max_gap = 0u32;
    for w in positions.windows(2) {
        max_gap = max_gap.max(w[1] - w[0] - 1);
    }
    let current_gap = match positions.last() {
        Some(&p) => draws.len() as u32 - 1 - p,
        None => draws.len() as u32,
    };
    let mut max_series = 0u32;
    let mut cur = 0u32;
    for w in positions.windows(2) {
        if w[1] == w[0] + 1 {
            cur += 1;
            max_series = max_series.max(cur);
        } else {
            cur = 0;
        }
    }
    if !positions.is_empty() {
        max_series = max_series.max(1);
    }
    SetTestResult {
        nums: nums.to_vec(),
        from_hits,
        to_hits,
        positions,
        events,
        max_gap,
        current_gap,
        max_series,
        hit_hist,
    }
}

/// Analiza 13: szukanie najlepszej metody typowania.
/// Metody: dla każdego losowania (od pozycji `warmup`) budowany jest ranking
/// liczb po wystąpieniach w poprzednich `window` losowaniach i wybierane
/// jest `pick` liczb: najczęstszych (Hot), najrzadszych (Cold),
/// najdłużej nieobecnych (Gap). Zwraca rozkład trafień każdej metody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Hot,
    Cold,
    Gap,
}

impl Method {
    pub fn label(self) -> &'static str {
        match self {
            Method::Hot => "Najczęstsze (hot)",
            Method::Cold => "Najrzadsze (cold)",
            Method::Gap => "Najdłuższa przerwa (gap)",
        }
    }
}

pub struct MethodResult {
    pub method: Method,
    pub pick: usize,
    pub window: u32,
    pub hit_hist: Vec<u32>,
    pub avg_hits: f64,
    pub max_hits: u32,
}

pub fn best_method(draws: &[Draw], max_num: u8, pick: usize, window: u32) -> Vec<MethodResult> {
    let mut results = Vec::new();
    for &method in &[Method::Hot, Method::Cold, Method::Gap] {
        let mut hist = vec![0u32; pick + 1];
        let mut total = 0u64;
        let mut max_hits = 0u32;
        let start = window as usize;
        for t in start..draws.len() {
            let slice = &draws[t - start..t];
            let mut counts = vec![(0u32, 0u32, 0u32); max_num as usize + 1]; // (count, gap, num)
            for i in 1..=max_num as usize {
                let m = mask_of(&[i as u8]);
                let mut last: Option<usize> = None;
                let mut c = 0u32;
                for (j, d) in slice.iter().enumerate() {
                    if d.mask & m != 0 {
                        c += 1;
                        last = Some(j);
                    }
                }
                let gap = match last {
                    Some(l) => (slice.len() - 1 - l) as u32,
                    None => slice.len() as u32,
                };
                counts[i] = (c, gap, i as u32);
            }
            let mut order: Vec<(u32, u32, u32)> = counts.into_iter().skip(1).collect();
            match method {
                Method::Hot => order.sort_by(|a, b| b.0.cmp(&a.0).then(b.2.cmp(&a.2))),
                Method::Cold => order.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2))),
                Method::Gap => order.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2))),
            }
            let mut picked = 0u128;
            for &(_, _, n) in order.iter().take(pick) {
                picked |= 1u128 << (n - 1);
            }
            let h = draws[t].hits(picked);
            if h as usize <= pick {
                hist[h as usize] += 1;
            }
            total += h as u64;
            max_hits = max_hits.max(h);
        }
        let n_draws = draws.len().saturating_sub(start) as f64;
        results.push(MethodResult {
            method,
            pick,
            window,
            hit_hist: hist,
            avg_hits: if n_draws > 0.0 { total as f64 / n_draws } else { 0.0 },
            max_hits,
        });
    }
    results
}

/// Analiza 15: trendy zestawu — wzorce trafień w kolejnych losowaniach.
pub struct SetTrend {
    /// sekwencja trafień (per losowanie)
    pub hits_seq: Vec<u32>,
    pub avg_hits: f64,
    /// wzorzec -> ile razy (wzorzec = krotka trafień w oknie `pattern_len`)
    pub patterns: Vec<(Vec<u32>, u32)>,
    /// maksymalna seria losowań z rzędu z trafieniem >= min_hits
    pub max_hit_series: u32,
}

pub fn set_trends(draws: &[Draw], nums: &[u8], pattern_len: usize, min_hits: u32) -> SetTrend {
    let mask = mask_of(nums);
    let hits_seq: Vec<u32> = draws.iter().map(|d| d.hits(mask)).collect();
    let avg_hits = if hits_seq.is_empty() {
        0.0
    } else {
        hits_seq.iter().sum::<u32>() as f64 / hits_seq.len() as f64
    };
    let mut patterns: std::collections::HashMap<Vec<u32>, u32> = std::collections::HashMap::new();
    if pattern_len > 0 && hits_seq.len() >= pattern_len {
        for w in hits_seq.windows(pattern_len) {
            *patterns.entry(w.to_vec()).or_insert(0) += 1;
        }
    }
    let mut patterns: Vec<(Vec<u32>, u32)> = patterns.into_iter().collect();
    patterns.sort_by(|a, b| b.1.cmp(&a.1));
    let mut max_hit_series = 0u32;
    let mut cur = 0u32;
    for &h in &hits_seq {
        if h >= min_hits.max(1) {
            cur += 1;
            max_hit_series = max_hit_series.max(cur);
        } else {
            cur = 0;
        }
    }
    SetTrend { hits_seq, avg_hits, patterns, max_hit_series }
}

/// Analiza 20: sortowanie wielu zestawów wg kryteriów.
/// Zestawy podane tekstowo (wiele linii, liczby po przecinku/spacji).
pub fn parse_sets(text: &str) -> Vec<Vec<u8>> {
    text.lines()
        .filter_map(|line| {
            let nums: Vec<u8> = line
                .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
                .filter(|t| !t.is_empty())
                .filter_map(|t| t.trim().parse::<u8>().ok())
                .collect();
            if nums.is_empty() {
                None
            } else {
                let mut n = nums;
                n.sort();
                n.dedup();
                Some(n)
            }
        })
        .collect()
}

pub fn sort_sets(draws: &[Draw], sets: &[Vec<u8>], crit: SetCriterion, descending: bool) -> Vec<SetStats> {
    let mut out: Vec<SetStats> = sets.par_iter().map(|s| set_stats(draws, s)).collect();
    let p = super::combos::RankParams {
        universe: vec![],
        size: 0,
        criterion: crit,
        descending,
        min_count: 0,
        limit: usize::MAX,
    };
    super::combos::sort_results(&mut out, &p);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(no: u32, nums: &[u8]) -> Draw {
        Draw::new(no, String::new(), nums.to_vec(), None)
    }

    #[test]
    fn tens_hist() {
        let draws = vec![d(1, &[1, 2, 3]), d(2, &[4, 5, 6]), d(3, &[1, 2, 9])];
        let r = tens_and_certs(&draws, &[1, 2, 3, 4], 9, 0);
        assert_eq!(r.hist[3], 1);
        assert_eq!(r.hist[0], 0);
        assert_eq!(r.hist[2], 1);
        assert_eq!(r.hist[1], 1);
        // 7 i 8 nigdy nie wystąpiły (9 wystąpiła w d3) — na szczycie rankingu
        assert_eq!(r.pewniaki[0].0, 7);
        assert_eq!(r.pewniaki[1].0, 8);
        // trzecia: liczba 3 (ostatni raz w 1. losowaniu — przerwa 2)
        assert_eq!(r.pewniaki[2].0, 3);
        assert_eq!(r.pewniaki[2].1, 2);
    }

    #[test]
    fn test_set_between() {
        let draws = vec![d(1, &[1, 2]), d(2, &[1, 9]), d(3, &[1, 2])];
        let r = test_set(&draws, &[1, 2], 2, 2);
        assert_eq!(r.events, 2);
        assert_eq!(r.positions, vec![0, 2]);
        assert_eq!(r.max_gap, 1);
        assert_eq!(r.hit_hist, vec![0, 1, 2]);
    }

    #[test]
    fn trends() {
        let draws = vec![d(1, &[1, 2]), d(2, &[1]), d(3, &[1, 2])];
        let t = set_trends(&draws, &[1, 2], 2, 1);
        assert_eq!(t.hits_seq, vec![2, 1, 2]);
        assert_eq!(t.patterns[0].1, 1);
    }

    #[test]
    fn parse_and_sort() {
        let text = "1,2,3\n4,5,6 7\n8 9";
        let sets = parse_sets(text);
        assert_eq!(sets.len(), 3);
        assert_eq!(sets[1], vec![4, 5, 6, 7]);
    }

    #[test]
    fn sys3() {
        let draws = vec![d(1, &[1, 2, 3, 4, 5]), d(2, &[1, 2, 3, 6, 7])];
        let r = system3(&draws, &[vec![1, 2, 3, 4, 5], vec![6, 7, 8, 9, 10]]);
        assert_eq!(r.hit_hist[5], 1);
        assert_eq!(r.hit_hist[3], 1);
        assert_eq!(r.good_draws.len(), 2);
    }
}
