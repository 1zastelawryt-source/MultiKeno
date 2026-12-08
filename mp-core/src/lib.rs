//! mp-core — silnik obliczeniowy aplikacji MultiPairs (odpowiednik
//! funkcjonalny oryginalnego programu do analizy gier liczbowych).
//!
//! Wszystkie 25 analiz klasycznego programu + Kalkulatory + Losowania.
//! Implementacja współczesna: bitboardy u128, pełny paralelizm (rayon),
//! dokładna arytmetyka liczb całkowitych (bez utraty dokładności).

pub mod analyze {
    pub mod common;
    pub mod combos;
    pub mod draws;
    pub mod sets;
    pub mod singles;
}

pub mod import;
pub mod model;
pub mod payouts;
pub mod sysgen;

pub use analyze::combos::SetStats;
pub use model::{Draw, DrawStore, GameKind};

#[cfg(test)]
mod tests {
    use super::*;

    /// Test integracyjny: kompletacja 20/70 (Keno) i analiza 01.
    #[test]
    fn integration_keno_analysis1() {
        let mut st = DrawStore::new(GameKind::Keno);
        // syntetyczne losowania 20 z 70
        let mut x: u32 = 123456789;
        for no in 1..=1000u32 {
            let mut nums = Vec::with_capacity(20);
            let mut m = 0u128;
            while nums.len() < 20 {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                let n = (x % 70) as u8 + 1;
                if (m >> (n - 1)) & 1 == 0 {
                    m |= 1 << (n - 1);
                    nums.push(n);
                }
            }
            nums.sort();
            st.upsert(Draw::new(no, "2024".into(), nums, None));
        }
        let rows = analyze::singles::analyze_numbers(
            &st.draws,
            70,
            analyze::singles::NumberCriterion::Occurrences,
            analyze::common::SortDir::Desc,
        );
        assert_eq!(rows.len(), 70);
        let total: u32 = rows.iter().map(|r| r.stats.count).sum();
        assert_eq!(total, 20000); // 1000 losowań x 20 liczb
    }
}
