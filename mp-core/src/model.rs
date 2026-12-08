//! Model danych: gry liczbowe, losowania, baza losowań.
//! Liczby reprezentowane jako bitboard u128 (numery 1..=80) — szybkość
//! operacji zbiorowych (AND + POPCNT) bez straty dokładności.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum GameKind {
    MultiMulti,
    MultiMultiPlus,
    MiniLotto,
    Lotto,
    LottoPlus,
    Keno,
    Kaskada,
    EkstraPensja,
    EkstraPremia,
    Eurojackpot,
    Szybkie600,
    Custom,
}

impl GameKind {
    pub fn label(self) -> &'static str {
        match self {
            GameKind::MultiMulti => "Multi Multi",
            GameKind::MultiMultiPlus => "Multi Multi Plus",
            GameKind::MiniLotto => "Mini Lotto",
            GameKind::Lotto => "Lotto",
            GameKind::LottoPlus => "Lotto Plus",
            GameKind::Keno => "Keno",
            GameKind::Kaskada => "Kaskada",
            GameKind::EkstraPensja => "Ekstra Pensja",
            GameKind::EkstraPremia => "Ekstra Premia",
            GameKind::Eurojackpot => "Eurojackpot",
            GameKind::Szybkie600 => "Szybkie 600",
            GameKind::Custom => "Własna",
        }
    }

    /// Konfiguracja gry: maks. liczba, ilość losowanych liczb, czy istnieje "plus".
    pub fn config(self) -> GameConfig {
        match self {
            GameKind::MultiMulti | GameKind::MultiMultiPlus => {
                GameConfig { max_num: 80, draw_size: 20, has_plus: true }
            }
            GameKind::MiniLotto => GameConfig { max_num: 42, draw_size: 5, has_plus: false },
            GameKind::Lotto | GameKind::LottoPlus => {
                GameConfig { max_num: 49, draw_size: 6, has_plus: false }
            }
            GameKind::Keno => GameConfig { max_num: 70, draw_size: 20, has_plus: false },
            GameKind::Kaskada => GameConfig { max_num: 24, draw_size: 12, has_plus: false },
            GameKind::EkstraPensja => {
                GameConfig { max_num: 40, draw_size: 5, has_plus: false }
            }
            GameKind::EkstraPremia => {
                GameConfig { max_num: 40, draw_size: 5, has_plus: false }
            }
            GameKind::Eurojackpot => {
                GameConfig { max_num: 50, draw_size: 5, has_plus: false }
            }
            GameKind::Szybkie600 => GameConfig { max_num: 32, draw_size: 6, has_plus: false },
            GameKind::Custom => GameConfig { max_num: 80, draw_size: 20, has_plus: false },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConfig {
    pub max_num: u8,
    pub draw_size: u8,
    pub has_plus: bool,
}

impl GameConfig {
    /// Maska bitowa liczb 1..=max_num.
    pub fn full_mask(&self) -> u128 {
        if self.max_num >= 128 {
            u128::MAX
        } else {
            (1u128 << self.max_num) - 1
        }
    }
}

/// Jedno losowanie. `mask` ma ustawione bity dla liczb 1..=max_num
/// (bit i-1 odpowiada liczbie i). `plus` — liczba "plus" (Multi Multi).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Draw {
    pub no: u32,
    pub date: String,
    pub mask: u128,
    pub numbers: Vec<u8>,
    pub plus: Option<u8>,
}

impl Draw {
    pub fn new(no: u32, date: String, numbers: Vec<u8>, plus: Option<u8>) -> Draw {
        let mut mask = 0u128;
        for &n in &numbers {
            if (1..=128).contains(&n) {
                mask |= 1u128 << (n - 1);
            }
        }
        Draw { no, date, mask, numbers, plus }
    }

    #[inline]
    pub fn contains(&self, n: u8) -> bool {
        n >= 1 && n <= 128 && (self.mask >> (n - 1)) & 1 == 1
    }

    #[inline]
    pub fn hits(&self, set_mask: u128) -> u32 {
        (self.mask & set_mask).count_ones()
    }
}

/// Baza losowań jednej gry. Utrzymywana posortowana rosnąco po numerze.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DrawStore {
    pub game: Option<GameKind>,
    pub draws: Vec<Draw>,
}

impl DrawStore {
    pub fn new(game: GameKind) -> DrawStore {
        DrawStore { game: Some(game), draws: Vec::new() }
    }

    pub fn config(&self) -> GameConfig {
        self.game.map(|g| g.config()).unwrap_or(GameConfig {
            max_num: 80,
            draw_size: 20,
            has_plus: false,
        })
    }

    pub fn len(&self) -> usize {
        self.draws.len()
    }

    pub fn is_empty(&self) -> bool {
        self.draws.is_empty()
    }

    /// Dodaje losowanie; jeśli istnieje o tym samym numerze — nadpisuje.
    pub fn upsert(&mut self, d: Draw) {
        match self.draws.binary_search_by(|x| x.no.cmp(&d.no)) {
            Ok(i) => self.draws[i] = d,
            Err(i) => self.draws.insert(i, d),
        }
    }

    pub fn remove_no(&mut self, no: u32) -> bool {
        match self.draws.binary_search_by(|x| x.no.cmp(&no)) {
            Ok(i) => {
                self.draws.remove(i);
                true
            }
            Err(_) => false,
        }
    }

    /// Zakres losowań po numerach [from, to] (włącznie).
    pub fn range(&self, from: u32, to: u32) -> &[Draw] {
        let lo = self.draws.lower_bound_by(|x| x.no.cmp(&from));
        let hi = self.draws.upper_bound_by(|x| x.no.cmp(&to));
        &self.draws[lo..hi]
    }

    pub fn next_no(&self) -> u32 {
        self.draws.last().map(|d| d.no + 1).unwrap_or(1)
    }
}

trait LowerBound {
    fn lower_bound_by<F: FnMut(&Draw) -> std::cmp::Ordering>(&self, f: F) -> usize;
    fn upper_bound_by<F: FnMut(&Draw) -> std::cmp::Ordering>(&self, f: F) -> usize;
}
impl LowerBound for [Draw] {
    fn lower_bound_by<F: FnMut(&Draw) -> std::cmp::Ordering>(&self, mut f: F) -> usize {
        let mut lo = 0usize;
        let mut hi = self.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if f(&self[mid]) == std::cmp::Ordering::Less {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
    fn upper_bound_by<F: FnMut(&Draw) -> std::cmp::Ordering>(&self, mut f: F) -> usize {
        let mut lo = 0usize;
        let mut hi = self.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if f(&self[mid]) != std::cmp::Ordering::Greater {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

/// Zamieniarka: różne gry w jednej bazie plikowej (jak w oryginale:
/// ustawienia per gra). Klucz — nazwa gry.
pub type GameDatabases = HashMap<String, DrawStore>;

/// Pomocnicze: maska zbioru liczb.
pub fn mask_of(nums: &[u8]) -> u128 {
    let mut m = 0u128;
    for &n in nums {
        if (1..=128).contains(&n) {
            m |= 1u128 << (n - 1);
        }
    }
    m
}

/// Liczby z maski (rosnąco).
pub fn nums_of(mask: u128) -> Vec<u8> {
    let mut v = Vec::new();
    let mut m = mask;
    while m != 0 {
        let b = m.trailing_zeros() as u8;
        v.push(b + 1);
        m &= m - 1;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_mask_hits() {
        let d = Draw::new(1, "2020-01-01".into(), vec![1, 5, 70], None);
        assert!(d.contains(5));
        assert!(!d.contains(6));
        assert_eq!(d.hits(mask_of(&[5, 70, 80])), 2);
    }

    #[test]
    fn store_upsert_range() {
        let mut s = DrawStore::new(GameKind::Keno);
        for i in 1..=5u32 {
            s.upsert(Draw::new(i, "2020".into(), vec![i as u8, 2], None));
        }
        s.upsert(Draw::new(3, "2020".into(), vec![9, 9], None));
        assert_eq!(s.len(), 5);
        assert_eq!(s.range(2, 4).len(), 3);
        assert_eq!(s.next_no(), 6);
    }
}
