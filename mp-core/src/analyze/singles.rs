//! Analizy pojedynczych liczb: 01 (wystąpienia), 06 (sortowanie liczb + TESTER),
//! 14 (trendy liczb), 21 (liczby po liczbach), 22 (grupowanie co x losowań),
//! 23 (przerwy liczb).

use super::common::{positions_of, OccStats, SortDir};
use crate::model::{nums_of, Draw};

/// Kryterium sortowania pojedynczych liczb (analiza 06).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberCriterion {
    Occurrences,
    MaxGap,
    AvgGap,
    CurrentGap,
    MaxSeries,
    LastSeen,
    Number,
    MaxGapMinusCurrent,
}

/// Wiersz analizy pojedynczych liczb.
#[derive(Debug, Clone)]
pub struct NumberRow {
    pub number: u8,
    pub stats: OccStats,
}

fn rows_for(draws: &[Draw], max_num: u8) -> Vec<NumberRow> {
    let mut masks: Vec<Vec<u32>> = vec![Vec::new(); max_num as usize + 1];
    for (i, d) in draws.iter().enumerate() {
        let mut m = d.mask;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            if b < masks.len() {
                masks[b].push(i as u32);
            }
            m &= m - 1;
        }
    }
    (1..=max_num as u32)
        .map(|n| {
            let stats = OccStats::from_positions(&masks[(n - 1) as usize], draws.len() as u32);
            NumberRow { number: n as u8, stats }
        })
        .collect()
}

/// Analiza 01 / 06 / 23: statystyki wszystkich liczb.
/// Kryterium sortowania + kierunek.
pub fn analyze_numbers(
    draws: &[Draw],
    max_num: u8,
    crit: NumberCriterion,
    dir: SortDir,
) -> Vec<NumberRow> {
    let mut rows = rows_for(draws, max_num);
    rows.sort_by(|a, b| {
        let key = |r: &NumberRow| match crit {
            NumberCriterion::Occurrences => r.stats.count as f64,
            NumberCriterion::MaxGap => r.stats.max_gap as f64,
            NumberCriterion::AvgGap => r.stats.avg_gap,
            NumberCriterion::CurrentGap => r.stats.current_gap as f64,
            NumberCriterion::MaxSeries => r.stats.max_series as f64,
            NumberCriterion::LastSeen => r.stats.last_pos.unwrap_or(u32::MAX) as f64,
            NumberCriterion::Number => r.number as f64,
            NumberCriterion::MaxGapMinusCurrent => r.stats.max_gap as f64 - r.stats.current_gap as f64,
        };
        let (ka, kb) = (key(a), key(b));
        match dir {
            SortDir::Asc => ka.partial_cmp(&kb).unwrap().then(a.number.cmp(&b.number)),
            SortDir::Desc => kb.partial_cmp(&ka).unwrap().then(b.number.cmp(&a.number)),
        }
    });
    rows
}

/// Analiza 14: trendy jednej liczby — wzorce przerw.
/// Zwraca (przerwy, histogram przerw: (wartość przerwy -> ile razy),
///  powtórzenia przerw jedna po drugiej: (gap -> ile razy ta sama przerwa
///  wystąpiła w dwóch kolejnych odstępach)).
pub fn number_trends(draws: &[Draw], number: u8) -> (Vec<u32>, Vec<(u32, u32)>, Vec<(u32, u32)>) {
    let pos = positions_of(draws, crate::model::mask_of(&[number]));
    let s = OccStats::from_positions(&pos, draws.len() as u32);
    let mut hist: Vec<(u32, u32)> = Vec::new();
    for &g in &s.gaps {
        match hist.binary_search_by(|(v, _)| v.cmp(&g)) {
            Ok(i) => hist[i].1 += 1,
            Err(i) => hist.insert(i, (g, 1)),
        }
    }
    let mut repeats: Vec<(u32, u32)> = Vec::new();
    for w in s.gaps.windows(2) {
        if w[0] == w[1] {
            match repeats.binary_search_by(|(v, _)| v.cmp(&w[0])) {
                Ok(i) => repeats[i].1 += 1,
                Err(i) => repeats.insert(i, (w[0], 1)),
            }
        }
    }
    (s.gaps, hist, repeats)
}

/// Analiza 21: liczby padające w losowaniu następującym po wystąpieniu
/// podanej liczby. Zwraca pary (liczba, ile razy padła bezpośrednio po).
pub fn numbers_after(draws: &[Draw], number: u8) -> Vec<(u8, u32)> {
    let mut counts = vec![0u32; 81];
    let mut total = 0u32;
    for (i, d) in draws.iter().enumerate() {
        if d.contains(number) {
            if let Some(next) = draws.get(i + 1) {
                let mut m = next.mask;
                while m != 0 {
                    let b = m.trailing_zeros() as usize;
                    if b < counts.len() {
                        counts[b] += 1;
                    }
                    m &= m - 1;
                }
                total += 1;
            }
        }
    }
    let mut v: Vec<(u8, u32)> =
        counts.iter().enumerate().filter(|(i, _)| *i > 0 && *i < 80).map(|(i, &c)| ((i + 1) as u8, c)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.insert(0, (0, total)); // (0, total) — znacznik liczby przejść
    v
}

/// Analiza 22: grupowanie losowań w bloki po `x` losowań.
/// Zwraca per liczba: wystąpienia w każdym bloku (blok 0 = najstarszy).
pub struct GroupedRow {
    pub number: u8,
    pub per_block: Vec<u32>,
    pub total: u32,
    pub max_block: u32,
    /// ile bloków z rzędu (do końca) liczba nie wystąpiła
    pub absent_streak_blocks: u32,
    /// maksymalna seria bloków z rzędu z wystąpieniem
    pub max_block_series: u32,
}

pub fn group_by_blocks(draws: &[Draw], max_num: u8, x: u32) -> Vec<GroupedRow> {
    let nblocks = (draws.len() as u32 + x - 1) / x;
    let mut rows = Vec::with_capacity(max_num as usize);
    for n in 1..=max_num {
        let mask = crate::model::mask_of(&[n]);
        let mut per = vec![0u32; nblocks as usize];
        for (i, d) in draws.iter().enumerate() {
            if d.mask & mask != 0 {
                per[i / x as usize] += 1;
            }
        }
        let total: u32 = per.iter().sum();
        let max_block = per.iter().copied().max().unwrap_or(0);
        let mut absent = 0u32;
        for &b in per.iter().rev() {
            if b == 0 {
                absent += 1;
            } else {
                break;
            }
        }
        let mut max_ser = 0u32;
        let mut cur = 0u32;
        for &b in &per {
            if b > 0 {
                cur += 1;
                max_ser = max_ser.max(cur);
            } else {
                cur = 0;
            }
        }
        rows.push(GroupedRow {
            number: n,
            per_block: per,
            total,
            max_block,
            absent_streak_blocks: absent,
            max_block_series: max_ser,
        });
    }
    rows
}

/// Analiza 23: szczegółowy rozkład przerw jednej liczby (histogram).
pub fn gap_histogram(stats: &OccStats) -> Vec<(u32, u32)> {
    let mut hist: Vec<(u32, u32)> = Vec::new();
    for &g in &stats.gaps {
        match hist.binary_search_by(|(v, _)| v.cmp(&g)) {
            Ok(i) => hist[i].1 += 1,
            Err(i) => hist.insert(i, (g, 1)),
        }
    }
    hist
}

/// TESTER (w analize 06): statystyka podanego zestawu liczb.
pub fn tester(draws: &[Draw], nums: &[u8]) -> (OccStats, Vec<(u8, OccStats)>) {
    let mask = crate::model::mask_of(nums);
    let pos = positions_of(draws, mask);
    let whole = OccStats::from_positions(&pos, draws.len() as u32);
    let mut per = Vec::new();
    for &n in nums {
        let p = positions_of(draws, crate::model::mask_of(&[n]));
        per.push((n, OccStats::from_positions(&p, draws.len() as u32)));
    }
    (whole, per)
}

/// Liczby zestawu z maski (używane w GUI).
pub fn set_numbers(mask: u128) -> Vec<u8> {
    nums_of(mask)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(no: u32, nums: &[u8]) -> Draw {
        Draw::new(no, String::new(), nums.to_vec(), None)
    }

    #[test]
    fn analyze_numbers_sort() {
        let draws = vec![d(1, &[1]), d(2, &[1]), d(3, &[2])];
        let rows = analyze_numbers(&draws, 3, NumberCriterion::Occurrences, SortDir::Desc);
        assert_eq!(rows[0].number, 1);
        assert_eq!(rows[0].stats.count, 2);
        assert_eq!(rows[0].stats.max_series, 2);
    }

    #[test]
    fn after_number() {
        let draws = vec![d(1, &[1]), d(2, &[5, 6]), d(3, &[1]), d(4, &[5])];
        let v = numbers_after(&draws, 1);
        assert_eq!(v[0].1, 2); // dwa przejścia
        assert_eq!(v[1], (5, 2));
    }

    #[test]
    fn grouping() {
        let draws: Vec<Draw> = (1..=6).map(|i| d(i, &[1])).collect();
        let rows = group_by_blocks(&draws, 2, 2);
        assert_eq!(rows[0].per_block, vec![2, 2, 2]);
        assert_eq!(rows[0].max_block_series, 3);
    }
}
