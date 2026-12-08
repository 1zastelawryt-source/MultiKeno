//! Analizy losowań: 04 (podobne losowania), 05 (mapa rozkładu liczb),
//! 12 (parametry losowań).

use crate::model::{nums_of, Draw};

/// Analiza 04: losowania podobne do zadanego (bazowego).
/// Szuka losowań mających co najmniej `min_hits` wspólnych liczb.
#[derive(Debug, Clone)]
pub struct SimilarDraw {
    pub no: u32,
    pub date: String,
    pub common: Vec<u8>,
    pub different: Vec<u8>, // liczby losowania bazowego nieobecne w znalezionym
}

pub fn similar_draws(draws: &[Draw], base_no: u32, min_hits: u32) -> Vec<SimilarDraw> {
    let base = match draws.iter().find(|d| d.no == base_no) {
        Some(d) => d,
        None => return Vec::new(),
    };
    let bm = base.mask;
    let base_nums = nums_of(bm);
    draws
        .iter()
        .filter(|d| d.no != base_no)
        .filter_map(|d| {
            let common_mask = d.mask & bm;
            let common = nums_of(common_mask);
            if (common.len() as u32) >= min_hits {
                let different = base_nums.iter().copied().filter(|n| !d.contains(*n)).collect();
                Some(SimilarDraw {
                    no: d.no,
                    date: d.date.clone(),
                    common,
                    different,
                })
            } else {
                None
            }
        })
        .collect()
}

/// Analiza 05: mapa rozkładu liczb — macierz losowania × liczby.
/// Zwraca wiersze: (nr losowania, data, maska, liczba trafionych wiersz=20).
pub struct MapRow {
    pub no: u32,
    pub date: String,
    pub mask: u128,
    pub count: u8,
}

pub fn number_map(draws: &[Draw]) -> Vec<MapRow> {
    draws
        .iter()
        .map(|d| MapRow {
            no: d.no,
            date: d.date.clone(),
            mask: d.mask,
            count: d.mask.count_ones() as u8,
        })
        .collect()
}

/// Sumy kolumn mapy (wystąpienia każdej liczby w pokazanym zakresie).
pub fn map_column_sums(draws: &[Draw], max_num: u8) -> Vec<u32> {
    let mut sums = vec![0u32; max_num as usize + 1];
    for d in draws {
        let mut m = d.mask;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            if b < sums.len() {
                sums[b] += 1;
            }
            m &= m - 1;
        }
    }
    sums
}

/// Analiza 12: parametry pojedynczych losowań.
#[derive(Debug, Clone)]
pub struct DrawParams {
    pub no: u32,
    pub date: String,
    pub sum: u32,
    pub even: u32,
    pub odd: u32,
    pub low: u32,    // 1..=max/2
    pub high: u32,   // > max/2
    pub spread: u32, // max - min
    /// powtórzenia z poprzedniego losowania
    pub repeated_prev: u32,
    /// liczby w dziesiątkach (0-9, 10-19, ...)
    pub decade_sums: [u32; 8],
}

pub fn draw_params(draws: &[Draw], max_num: u8) -> Vec<DrawParams> {
    let half = max_num / 2;
    let mut out = Vec::with_capacity(draws.len());
    for (i, d) in draws.iter().enumerate() {
        let nums = nums_of(d.mask);
        let sum: u32 = nums.iter().map(|&n| n as u32).sum();
        let even = nums.iter().filter(|&&n| n % 2 == 0).count() as u32;
        let odd = nums.len() as u32 - even;
        let low = nums.iter().filter(|&&n| n <= half).count() as u32;
        let high = nums.len() as u32 - low;
        let spread = nums.last().copied().unwrap_or(0) as u32 - nums.first().copied().unwrap_or(0) as u32;
        let repeated_prev = if i > 0 {
            (d.mask & draws[i - 1].mask).count_ones()
        } else {
            0
        };
        let mut decade_sums = [0u32; 8];
        for &n in &nums {
            let dec = (n as usize - 1) / 10;
            if dec < 8 {
                decade_sums[dec] += 1;
            }
        }
        out.push(DrawParams {
            no: d.no,
            date: d.date.clone(),
            sum,
            even,
            odd,
            low,
            high,
            spread,
            repeated_prev,
            decade_sums,
        });
    }
    out
}

/// Statystyki zagregowane parametrów losowań (analiza 12, część zbiorcza).
pub struct ParamStats {
    pub sum_min: u32,
    pub sum_max: u32,
    pub sum_avg: f64,
    pub even_avg: f64,
    pub repeated_prev_avg: f64,
    pub most_common_sum: (u32, u32),
}

pub fn param_stats(params: &[DrawParams]) -> ParamStats {
    if params.is_empty() {
        return ParamStats {
            sum_min: 0,
            sum_max: 0,
            sum_avg: 0.0,
            even_avg: 0.0,
            repeated_prev_avg: 0.0,
            most_common_sum: (0, 0),
        };
    }
    let sums: Vec<u32> = params.iter().map(|p| p.sum).collect();
    let sum_min = *sums.iter().min().unwrap();
    let sum_max = *sums.iter().max().unwrap();
    let sum_avg = sums.iter().sum::<u32>() as f64 / sums.len() as f64;
    let even_avg = params.iter().map(|p| p.even).sum::<u32>() as f64 / params.len() as f64;
    let repeated_prev_avg =
        params.iter().map(|p| p.repeated_prev).sum::<u32>() as f64 / params.len() as f64;
    let mut hist = std::collections::HashMap::new();
    for &s in &sums {
        *hist.entry(s).or_insert(0u32) += 1;
    }
    let most_common_sum = hist.into_iter().max_by_key(|(_, c)| *c).unwrap_or((0, 0));
    ParamStats {
        sum_min,
        sum_max,
        sum_avg,
        even_avg,
        repeated_prev_avg,
        most_common_sum,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(no: u32, nums: &[u8]) -> Draw {
        Draw::new(no, String::new(), nums.to_vec(), None)
    }

    #[test]
    fn similar() {
        let draws = vec![d(1, &[1, 2, 3, 4]), d(2, &[1, 2, 9, 10]), d(3, &[7, 8, 9, 10])];
        let s = similar_draws(&draws, 1, 2);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].no, 2);
        assert_eq!(s[0].common, vec![1, 2]);
        assert_eq!(s[0].different, vec![3, 4]);
    }

    #[test]
    fn params() {
        let draws = vec![d(1, &[1, 2, 3, 4]), d(2, &[2, 3, 4, 5])];
        let p = draw_params(&draws, 8);
        assert_eq!(p[0].sum, 10);
        assert_eq!(p[0].even, 2);
        assert_eq!(p[1].repeated_prev, 3);
        let st = param_stats(&p);
        assert_eq!((st.sum_min, st.sum_max), (10, 14));
    }
}
