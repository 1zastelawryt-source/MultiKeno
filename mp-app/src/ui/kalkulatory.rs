//! Kalkulatory gry: koszt gry systemem, prawdopodobieństwa trafień,
//! wartość oczekiwana i próg opłacalności.

use crate::state::AppState;
use eframe::egui::{self, RichText, Ui};

pub struct CalcState {
    pub n: String,
    pub k: String,
    pub stake: String,
    pub total: String,
    pub drawn: String,
    pub picks: String,
    pub hits: String,
}

impl Default for CalcState {
    fn default() -> Self {
        CalcState {
            n: "10".into(),
            k: "5".into(),
            stake: "2.50".into(),
            total: "80".into(),
            drawn: "20".into(),
            picks: "10".into(),
            hits: "5".into(),
        }
    }
}

pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.label(RichText::new("Kalkulatory").heading());
    ui.separator();

    ui.horizontal(|ui| {
        ui.label("Kalkulator dla gry:");
        ui.strong(state.game.label());
    });

    let cfg = state.game.config();
    let cs = &mut state.calc;
    if cs.total.trim().parse::<u32>() != Ok(cfg.max_num as u32) && cs.total != "80" {
        cs.total = cfg.max_num.to_string();
        cs.drawn = cfg.draw_size.to_string();
    }

    ui.add_space(8.0);
    egui::Grid::new("calc_cost").num_columns(2).show(ui, |ui| {
        ui.label("System: liczba skreśleń (n):");
        ui.text_edit_singleline(&mut cs.n);
        ui.end_row();
        ui.label("Liczby w zakładzie (k):");
        ui.text_edit_singleline(&mut cs.k);
        ui.end_row();
        ui.label("Stawka za zakład (zł):");
        ui.text_edit_singleline(&mut cs.stake);
        ui.end_row();
    });

    let n: usize = cs.n.trim().parse().unwrap_or(0);
    let k: usize = cs.k.trim().parse().unwrap_or(0);
    let stake: f64 = cs.stake.trim().replace(',', ".").parse().unwrap_or(0.0);
    let (bets, cost) = mp_core::payouts::system_cost(n, k, stake);
    ui.label(format!("Koszt gry pełnym systemem: {} zakładów × {:.2} zł = {:.2} zł", bets, stake, cost));

    ui.add_space(12.0);
    ui.separator();
    ui.label(RichText::new("Prawdopodobieństwo trafień").strong());
    egui::Grid::new("calc_prob").num_columns(2).show(ui, |ui| {
        ui.label("Maks. liczba w grze (np. 80):");
        ui.text_edit_singleline(&mut cs.total);
        ui.end_row();
        ui.label("Losowanych liczb (np. 20):");
        ui.text_edit_singleline(&mut cs.drawn);
        ui.end_row();
        ui.label("Twoje skreślenia (picks):");
        ui.text_edit_singleline(&mut cs.picks);
        ui.end_row();
        ui.label("Trafienia do policzenia (hits):");
        ui.text_edit_singleline(&mut cs.hits);
        ui.end_row();
    });

    let total: u32 = cs.total.trim().parse().unwrap_or(80);
    let drawn: u32 = cs.drawn.trim().parse().unwrap_or(20);
    let picks: u32 = cs.picks.trim().parse().unwrap_or(10);
    let hits: u32 = cs.hits.trim().parse().unwrap_or(5);
    let p = mp_core::payouts::probability(total, drawn, picks, hits);
    ui.label(format!(
        "P(trafienia = {}) przy {} skreśleniach w grze {}/{}: {}",
        hits,
        picks,
        drawn,
        total,
        format_prob(p)
    ));
    let p_ge: f64 = (hits..=picks).map(|h| mp_core::payouts::probability(total, drawn, picks, h)).sum();
    ui.label(format!("P(trafienia >= {}): {}", hits, format_prob(p_ge)));

    ui.add_space(12.0);
    ui.separator();
    ui.label(RichText::new("Wartość oczekiwana i próg opłacalności").strong());
    let table = mp_core::payouts::PayoutTable::for_game(state.game);
    let (ev, ratio) = mp_core::payouts::profitability(total, drawn, picks, table.stake, &table);
    ui.label(format!(
        "Gra: {}, stawka bazowa: {:.2} zł, {} skreśleń",
        state.game.label(),
        table.stake,
        picks
    ));
    ui.label(format!("Wartość oczekiwana zakładu: {:.4} zł", ev));
    if ratio.is_finite() {
        ui.label(format!("Współczynnik koszt/EV: {:.2}× (poniżej 1,00× gra +EV)", ratio));
    } else {
        ui.label("Brak wygranych w tabeli dla tej liczby skreśleń.");
    }
    ui.add_space(8.0);
    ui.label(RichText::new("Tabela wygranych (skreślenia → wygrane wg trafień, zł):").small());
    super::scroll(ui, |ui| {
        for (pk, wins) in &table.table {
            let w: Vec<String> = wins.iter().map(|w| format!("{:.2}", w)).collect();
            ui.monospace(format!("{:2} skr.: {}", pk, w.join(" | ")));
        }
    });
}

fn format_prob(p: f64) -> String {
    if p == 0.0 {
        "0".into()
    } else if p < 1e-6 {
        format!("{} (1 : {:.0})", p, 1.0 / p)
    } else {
        format!("{:.6} ({:.4}%)", p, p * 100.0)
    }
}
