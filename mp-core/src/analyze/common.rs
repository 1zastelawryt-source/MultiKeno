//! Wspólne typy i helpery analiz.

use crate::model::{nums_of, Draw};

/// Kryterium sortowania wyników analiz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

/// Statystyka wystąpień/przerw/serii jednej liczby (lub zestawu).
#[derive(Debug, Clone, Default)]
pub struct OccStats {
    pub count: u32,
    /// pozycje (indeksy w ciągu losowań, 0-based) wystąpień
    pub positions: Vec<u32>,
    /// przerwy = liczba losowań między kolejnymi wystąpieniami
    pub gaps: Vec<u32>,
    pub max_gap: u32,
    pub min_gap: u32,
    pub avg_gap: f64,
    /// aktualna przerwa (od ostatniego wystąpienia do końca zakresu)
    pub current_gap: u32,
    /// serie: długości kolejnych serii wystąpień w bezpośrednich losowaniach
    pub series: Vec<u32>,
    pub max_series: u32,
    pub first_pos: Option<u32>,
    pub last_pos: Option<u32>,
}

impl OccStats {
    /// Buduje statystykę z pozycji wystąpień (indeksy 0-based rosnąco)
    /// przy długości zakresu `total`.
    pub fn from_positions(positions: &[u32], total: u32) -> OccStats {
        let mut s = OccStats {
            count: positions.len() as u32,
            positions: positions.to_vec(),
            ..Default::default()
        };
        if positions.is_empty() {
            s.current_gap = total;
            return s;
        }
        s.first_pos = Some(positions[0]);
        s.last_pos = Some(*positions.last().unwrap());
        for w in positions.windows(2) {
            s.gaps.push(w[1] - w[0] - 1);
        }
        if !s.gaps.is_empty() {
            s.max_gap = *s.gaps.iter().max().unwrap();
            s.min_gap = *s.gaps.iter().min().unwrap();
            s.avg_gap = s.gaps.iter().sum::<u32>() as f64 / s.gaps.len() as f64;
        }
        s.current_gap = total - 1 - positions.last().unwrap();
        let mut cur = 1u32;
        for w in positions.windows(2) {
            if w[1] == w[0] + 1 {
                cur += 1;
            } else {
                s.series.push(cur);
                cur = 1;
            }
        }
        s.series.push(cur);
        s.max_series = *s.series.iter().max().unwrap();
        s
    }
}

/// Pozycje (indeksy 0-based w przekazanym wycinku) wystąpień maski,
/// tj. losowań, w których wszystkie liczby maski wystąpiły.
#[inline]
pub fn positions_of(draws: &[Draw], mask: u128) -> Vec<u32> {
    let mut v = Vec::new();
    for (i, d) in draws.iter().enumerate() {
        if d.mask & mask == mask {
            v.push(i as u32);
        }
    }
    v
}

/// Liczba losowań, w których trafiono dokładnie `hits` liczb z maski
/// (zwraca wektor indeksowany 0..=len(nums)).
pub fn hit_histogram(draws: &[Draw], nums: &[u8], max_hits: usize) -> Vec<u32> {
    let mask = crate::model::mask_of(nums);
    let mut h = vec![0u32; max_hits + 1];
    for d in draws {
        let n = d.hits(mask) as usize;
        if n <= max_hits {
            h[n] += 1;
        }
    }
    h
}

/// Współwystępowanie par liczb: macierz [a][b] -> liczba losowań,
/// w których obie liczby wystąpiły jednocześnie.
pub fn pair_matrix(draws: &[Draw], max_num: u8) -> Vec<Vec<u32>> {
    let n = max_num as usize + 1;
    let mut m = vec![vec![0u32; n]; n];
    for d in draws {
        let nums = nums_of(d.mask);
        for i in 0..nums.len() {
            for j in i + 1..nums.len() {
                m[nums[i] as usize][nums[j] as usize] += 1;
                m[nums[j] as usize][nums[i] as usize] += 1;
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Draw;

    fn d(no: u32, nums: &[u8]) -> Draw {
        Draw::new(no, String::new(), nums.to_vec(), None)
    }

    #[test]
    fn occ_stats_gaps_series() {
        let draws = vec![d(1, &[1]), d(2, &[2]), d(3, &[1, 2]), d(4, &[3]), d(5, &[1])];
        let p = positions_of(&draws, crate::model::mask_of(&[1]));
        assert_eq!(p, vec![0, 2, 4]);
        let s = OccStats::from_positions(&p, 5);
        assert_eq!(s.count, 3);
        assert_eq!(s.gaps, vec![1, 1]);
        assert_eq!(s.max_gap, 1);
        assert_eq!(s.current_gap, 0);
        assert_eq!(s.max_series, 1);
        assert_eq!(s.first_pos, Some(0));
    }

    #[test]
    fn hit_hist() {
        let draws = vec![d(1, &[1, 2, 3]), d(2, &[1, 2, 4])];
        assert_eq!(hit_histogram(&draws, &[1, 2], 2), vec![0, 0, 2]);
    }
}
