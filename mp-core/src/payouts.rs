//! Tabele wygranych gier, analiza 25 (testowanie kosztów gry,
//! z opcjonalną progresją stawek) oraz kalkulatory gry
//! (koszt systemu, próg opłacalności, prawdopodobieństwa).

use crate::model::{Draw, GameKind};
use serde::{Deserialize, Serialize};

/// Tabela wygranych: dla danej liczby skreśleń (klucz) — wektor wygranych
/// wg liczby trafień (indeks = trafienia). Kwoty w zł za pojedynczy zakład.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayoutTable {
    pub game: GameKind,
    /// stake = 1 jednostka (np. 1 zakład); kwoty podane w zł
    pub stake: f64,
    /// picks -> [wygrana dla 0 trafień, 1 trafienia, ...]
    pub table: Vec<(usize, Vec<f64>)>,
}

impl PayoutTable {
    pub fn for_game(kind: GameKind) -> PayoutTable {
        match kind {
            GameKind::Keno => keno_table(),
            GameKind::MultiMulti | GameKind::MultiMultiPlus => multi_multi_table(),
            GameKind::MiniLotto => mini_lotto_table(),
            GameKind::Lotto | GameKind::LottoPlus => lotto_table(),
            _ => simple_table(kind),
        }
    }

    /// Wygrana dla zakładu z `picks` skreśleń i `hits` trafień.
    pub fn win(&self, picks: usize, hits: usize) -> f64 {
        for (p, wins) in &self.table {
            if *p == picks {
                return wins.get(hits).copied().unwrap_or(0.0);
            }
        }
        0.0
    }
}

/// Keno (stawka 2 zł / skreślenie) — oficjalna tabela Lotto PL.
fn keno_table() -> PayoutTable {
    PayoutTable {
        game: GameKind::Keno,
        stake: 2.0,
        table: vec![
            (1, vec![0.0, 4.0]),
            (2, vec![0.0, 0.0, 12.0]),
            (3, vec![0.0, 2.0, 4.0, 28.0]),
            (4, vec![0.0, 0.0, 6.0, 24.0, 60.0]),
            (5, vec![0.0, 0.0, 4.0, 12.0, 40.0, 320.0]),
            (6, vec![0.0, 0.0, 4.0, 8.0, 24.0, 80.0, 1000.0]),
            (7, vec![0.0, 0.0, 2.0, 6.0, 16.0, 40.0, 200.0, 2000.0]),
            (8, vec![0.0, 0.0, 2.0, 4.0, 12.0, 28.0, 80.0, 400.0, 4000.0]),
            (9, vec![0.0, 0.0, 2.0, 4.0, 8.0, 20.0, 40.0, 100.0, 1000.0, 10000.0]),
            (10, vec![0.0, 0.0, 0.0, 4.0, 8.0, 16.0, 40.0, 80.0, 200.0, 2000.0, 20000.0]),
        ],
    }
}

/// Multi Multi (zakład 2,50 zł) — tabela dla zakładów zwykłych.
fn multi_multi_table() -> PayoutTable {
    PayoutTable {
        game: GameKind::MultiMulti,
        stake: 2.5,
        table: vec![
            (1, vec![0.0, 2.5]),
            (2, vec![0.0, 0.0, 12.5]),
            (3, vec![0.0, 0.0, 2.5, 25.0]),
            (4, vec![0.0, 0.0, 2.5, 25.0, 50.0]),
            (5, vec![0.0, 0.0, 0.0, 5.0, 25.0, 250.0]),
            (6, vec![0.0, 0.0, 0.0, 5.0, 25.0, 100.0, 750.0]),
            (7, vec![0.0, 0.0, 0.0, 5.0, 10.0, 50.0, 250.0, 1500.0]),
            (8, vec![0.0, 0.0, 0.0, 2.5, 10.0, 50.0, 150.0, 500.0, 2500.0]),
            (9, vec![0.0, 0.0, 0.0, 0.0, 10.0, 25.0, 100.0, 500.0, 1000.0, 5000.0]),
            (10, vec![0.0, 2.5, 5.0, 10.0, 25.0, 50.0, 100.0, 500.0, 1000.0, 2500.0, 25000.0]),
        ],
    }
}

fn mini_lotto_table() -> PayoutTable {
    PayoutTable {
        game: GameKind::MiniLotto,
        stake: 1.25,
        table: vec![(5, vec![0.0, 0.0, 0.0, 5.0, 50.0, 400.0])],
    }
}

fn lotto_table() -> PayoutTable {
    PayoutTable {
        game: GameKind::Lotto,
        stake: 3.0,
        table: vec![(6, vec![0.0, 0.0, 0.0, 24.0, 100.0, 5000.0, 2000000.0])],
    }
}

fn simple_table(kind: GameKind) -> PayoutTable {
    PayoutTable { game: kind, stake: 1.0, table: Vec::new() }
}

/// Analiza 25: wynik testowania kosztów gry.
pub struct CostResult {
    /// per losowanie: (nr, suma trafionych liczb we wszystkich zakładach,
    ///  koszt losowania, wygrana losowania, saldo skumulowane)
    pub rows: Vec<(u32, u32, f64, f64, f64)>,
    pub total_stake: f64,
    pub total_win: f64,
    pub balance: f64,
    pub roi: f64,
    pub best_draw: Option<(u32, f64)>,
    pub worst_draw: Option<(u32, f64)>,
}

/// Tabela progresji stawek: stawka rośnie po przegranej (indeks = liczba
/// przegranych z rzędu), np. [1, 2, 4, 8]. None — stała stawka.
pub struct CostParams {
    pub sets: Vec<Vec<u8>>,
    pub stake: f64,
    /// mnożniki stawki po przegranych (pierwszy = stawka bazowa)
    pub progression: Option<Vec<f64>>,
}

/// Testowanie kosztów gry: gra zestawami w każdym losowaniu zakresu.
pub fn test_costs(draws: &[Draw], p: &CostParams, table: &PayoutTable) -> CostResult {
    let mut rows = Vec::with_capacity(draws.len());
    let mut balance = 0.0;
    let mut total_stake = 0.0;
    let mut total_win = 0.0;
    let mut loss_streak = 0usize;
    let prog = p.progression.clone().unwrap_or_default();
    let mut best: Option<(u32, f64)> = None;
    let mut worst: Option<(u32, f64)> = None;

    for d in draws {
        let mult = if prog.is_empty() {
            1.0
        } else {
            prog[loss_streak.min(prog.len() - 1)]
        };
        let draw_stake = p.stake * mult * p.sets.len() as f64;
        let mut draw_win = 0.0;
        let mut hits_sum = 0u32;
        for s in &p.sets {
            let h = d.hits(crate::model::mask_of(s)) as usize;
            hits_sum += h as u32;
            draw_win += table.win(s.len(), h);
        }
        draw_win *= mult;
        balance += draw_win - draw_stake;
        total_stake += draw_stake;
        total_win += draw_win;
        if draw_win > draw_stake {
            loss_streak = 0;
        } else {
            loss_streak += 1;
        }
        let row = (d.no, hits_sum, draw_stake, draw_win, balance);
        match &best {
            Some((_, w)) if *w >= row.3 => {}
            _ => best = Some((d.no, row.3)),
        }
        match &worst {
            Some((_, w)) if *w <= row.3 => {}
            _ => worst = Some((d.no, row.3)),
        }
        rows.push(row);
    }
    let roi = if total_stake > 0.0 { (total_win - total_stake) / total_stake * 100.0 } else { 0.0 };
    CostResult { rows, total_stake, total_win, balance, roi, best_draw: best, worst_draw: worst }
}

// ------------------------------ Kalkulatory ------------------------------

/// Kalkulator kosztu gry systemem: C(n,k) zakładów po `stake`.
pub fn system_cost(n: usize, k: usize, stake: f64) -> (usize, f64) {
    let bets = crate::sysgen::choose(n, k);
    (bets, bets as f64 * stake)
}

/// Prawdopodobieństwo trafić dokładnie `hits` z `picks` liczb w grze
/// losującej `drawn` z `total` (rozkład hipergeometryczny).
pub fn probability(total: u32, drawn: u32, picks: u32, hits: u32) -> f64 {
    if hits > picks.min(drawn) {
        return 0.0;
    }
    if picks > hits + (total - drawn) && picks - hits > total - drawn {
        return 0.0;
    }
    let num = choose64(drawn as u64, hits as u64) * choose64((total - drawn) as u64, (picks - hits) as u64);
    let den = choose64(total as u64, picks as u64);
    if den == 0.0 {
        return 0.0;
    }
    num / den
}

fn choose64(n: u64, k: u64) -> f64 {
    if k > n {
        return 0.0;
    }
    let k = k.min(n - k);
    let mut r = 1.0f64;
    for i in 0..k {
        r = r * ((n - i) as f64) / (i as f64 + 1.0);
    }
    r
}

/// Wartość oczekiwana zakładu (zł) dla danej liczby skreśleń —
/// suma p(win(hits)) * wygrana(hits).
pub fn expected_value(total: u32, drawn: u32, picks: u32, table: &PayoutTable) -> f64 {
    let mut ev = 0.0;
    for hits in 0..=picks {
        ev += probability(total, drawn, picks, hits) * table.win(picks as usize, hits as usize);
    }
    ev
}

/// Próg opłacalności: minimalna wygrana gwarantowana (stała kwota na poziom
/// trafień), przy której EV >= stake; zwraca współczynnik stake/ev.
pub fn profitability(total: u32, drawn: u32, picks: u32, stake: f64, table: &PayoutTable) -> (f64, f64) {
    let ev = expected_value(total, drawn, picks, table);
    let ratio = if ev > 0.0 { stake / ev } else { f64::INFINITY };
    (ev, ratio)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keno_payout() {
        let t = keno_table();
        assert_eq!(t.win(10, 10), 20000.0);
        assert_eq!(t.win(4, 2), 6.0);
        assert_eq!(t.win(4, 1), 0.0);
    }

    #[test]
    fn probability_sums_to_one() {
        let s: f64 = (0..=6u32).map(|h| probability(80, 20, 6, h)).sum();
        assert!((s - 1.0).abs() < 1e-9);
        let s2: f64 = (0..=5u32).map(|h| probability(42, 5, 5, h)).sum();
        assert!((s2 - 1.0).abs() < 1e-9);
    }

    #[test]
    fn known_probability() {
        // P(6 z 6 w Lotto 6/49) = 1/13983816
        let p = probability(49, 6, 6, 6);
        assert!((p - 1.0 / 13983816.0).abs() < 1e-14);
    }

    #[test]
    fn cost_test() {
        let draws: Vec<Draw> = (1..=3)
            .map(|i| Draw::new(i, String::new(), vec![i as u8, 2, 3, 4, 5], None))
            .collect();
        let p = CostParams { sets: vec![vec![1, 2, 3, 4, 5]], stake: 2.0, progression: None };
        let t = keno_table();
        let r = test_costs(&draws, &p, &t);
        assert_eq!(r.rows.len(), 3);
        assert_eq!(r.rows[0].1, 5); // 5 trafień w 1. losowaniu
        assert!(r.total_win > 0.0);
    }

    #[test]
    fn system_cost_calc() {
        let (bets, cost) = system_cost(10, 5, 2.5);
        assert_eq!(bets, 252);
        assert_eq!(cost, 630.0);
    }
}
