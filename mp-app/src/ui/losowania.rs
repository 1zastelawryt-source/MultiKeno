//! Losowania — zarządzanie bazą: przegląd, dopisywanie, edycja, import
//! z pliku, aktualizacja z internetu, zmiana gry liczbowej.

use crate::Screen;
use eframe::egui::{self, RichText, Ui};

pub fn show(ui: &mut Ui, state: &mut crate::state::AppState, screen: &mut Screen) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Losowania").heading());
        ui.separator();
        ui.label("Gra:");
        super::game_selector(ui, state);
        ui.separator();
        let n = state.store().len();
        ui.label(format!("W bazie: {} losowań", n));
        if state.store().config().has_plus {
            ui.label("(gra z plusem)");
        }
    });
    ui.separator();

    ui.horizontal(|ui| {
        if ui.button("Zapisz bazę").clicked() {
            state.save();
        }
        if ui.button("Wczytaj z pliku...").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("Pliki tekstowe", &["txt", "csv"])
                .add_filter("Bazy JSON", &["json"])
                .pick_file()
            {
                let _ = load_any(state, &p);
            }
        }
        if ui.button("Aktualizuj z internetu").clicked() {
            let game = state.game;
            let mut st = state.store().clone();
            match mp_core::import::update_from_web(&mut st, game) {
                Ok(added) => {
                    state.stores.insert(game.label().to_string(), st);
                    state.status = if added > 0 {
                        format!("Pobrano {} nowych losowań.", added)
                    } else {
                        "Brak nowych losowań.".into()
                    };
                }
                Err(e) => state.status = format!("Aktualizacja nieudana: {}", e),
            }
        }
        if ui.button("MENU").clicked() {
            *screen = Screen::Menu;
        }
    });
    ui.separator();

    let mut action: Option<(String, u32)> = None;
    let mut del_no: Option<u32> = None;

    super::scroll(ui, |ui| {
        let store = state.store();
        egui::Grid::new("draws").striped(true).show(ui, |ui| {
            ui.strong("Nr");
            ui.strong("Data");
            ui.strong("Liczby");
            if store.config().has_plus {
                ui.strong("Plus");
            }
            ui.strong("");
            ui.end_row();
            for d in store.draws.iter().rev().take(500) {
                ui.monospace(format!("{}", d.no));
                ui.monospace(if d.date.is_empty() { "-".into() } else { d.date.clone() });
                ui.monospace(numbers_str(&d.numbers));
                if store.config().has_plus {
                    ui.monospace(d.plus.map(|p| format!("{:02}", p)).unwrap_or("-".into()));
                }
                if ui.small_button("edytuj").clicked() {
                    action = Some((format!("{};{};{}", d.no, d.date, numbers_str(&d.numbers)), d.no));
                }
                let no = d.no;
                if ui.small_button("usuń").clicked() {
                    del_no = Some(no);
                }
                ui.end_row();
            }
            ui.label(if store.draws.len() > 500 {
                format!("... (pokazuję ostatnie 500 z {})", store.draws.len())
            } else {
                String::new()
            });
        });
    });

    if let Some((text, _)) = action {
        state.edit_buf = text;
    }
    if let Some(no) = del_no {
        state.store_mut().remove_no(no);
        state.status = format!("Usunięto losowanie nr {}.", no);
    }

    ui.separator();
    ui.label(RichText::new("Dopisz / edytuj losowanie").strong());
    ui.label("Format: nr;data(DD.MM.RRRR);liczby po przecinku — data i nr opcjonalne");
    ui.text_edit_singleline(&mut state.edit_buf);
    ui.horizontal(|ui| {
        if ui.button("Dodaj do bazy").clicked() {
            match mp_core::import::parse_draws_text(&state.edit_buf.clone(), state.store().next_no()) {
                Ok(ds) => {
                    let cnt = ds.len();
                    for d in ds {
                        state.store_mut().upsert(d);
                    }
                    state.status = format!("Dodano {} losowań.", cnt);
                    state.save();
                }
                Err(e) => state.status = format!("Błąd: {}", e),
            }
        }
        ui.label(RichText::new(&state.status).small());
    });
}

fn numbers_str(nums: &[u8]) -> String {
    let mut s = String::new();
    for (i, &n) in nums.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        s.push_str(&format!("{:02}", n));
    }
    s
}

fn load_any(state: &mut crate::state::AppState, p: &std::path::Path) -> Result<usize, String> {
    if p.extension().map(|e| e == "json").unwrap_or(false) {
        let st = mp_core::import::load_store(p)?;
        let cnt = st.len();
        let g = st.game;
        state.stores.insert(g.map(|x| x.label().to_string()).unwrap_or_default(), st);
        if let Some(g) = g {
            state.game = g;
        }
        state.status = format!("Wczytano bazę: {} losowań.", cnt);
        Ok(cnt)
    } else {
        let text = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
        let ds = mp_core::import::parse_draws_text(&text, state.store().next_no())?;
        let cnt = ds.len();
        for d in ds {
            state.store_mut().upsert(d);
        }
        state.status = format!("Zaimportowano {} losowań.", cnt);
        Ok(cnt)
    }
}
