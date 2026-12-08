//! Losowania — zarządzanie bazą: przegląd, dopisywanie, edycja, import
//! z pliku, aktualizacja z internetu, zmiana gry liczbowej.

use crate::Screen;
use eframe::egui::{self, RichText, Ui};

pub fn show(ui: &mut Ui, state: &mut crate::state::AppState, screen: &mut Screen) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Zarządzanie losowaniami").heading());
        ui.separator();
        ui.label("Gra:");
        super::game_selector(ui, state);
        ui.separator();
        ui.label(format!("W bazie: {} losowań", state.store().len()));
    });
    ui.separator();

    // ---- siatka liczb 01..max do zaznaczania (jak w oryginale) ----
    let max_num = state.store().config().max_num;
    ui.label(format!(
        "Zaznacz wylosowane liczby w losowaniu nr {} i naciśnij 'Dopisz'",
        state.next_no
    ));
    egui::Grid::new("pick").num_columns(14).spacing([3.0, 3.0]).show(ui, |ui| {
        for n in 1..=max_num {
            let sel = state.picked.contains(&n);
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(format!("{:02}", n)).color(if sel {
                            egui::Color32::BLACK
                        } else {
                            egui::Color32::from_rgb(255, 220, 90)
                        }),
                    )
                    .fill(if sel {
                        egui::Color32::from_rgb(255, 200, 0)
                    } else {
                        egui::Color32::from_rgb(45, 45, 45)
                    })
                    .min_size(egui::vec2(34.0, 26.0)),
                )
                .clicked()
            {
                if sel {
                    state.picked.retain(|&x| x != n);
                } else {
                    state.picked.push(n);
                }
            }
            if n % 14 == 0 {
                ui.end_row();
            }
        }
    });

    ui.horizontal(|ui| {
        ui.label("Nr losowania:");
        ui.text_edit_singleline(&mut state.edit_no);
        if state.edit_no.trim().is_empty() {
            state.edit_no = state.next_no.to_string();
        }
        ui.label("Data (DD.MM.RRRR):");
        ui.text_edit_singleline(&mut state.edit_date);
    });

    // ---- przyciski jak w oryginale ----
    ui.horizontal(|ui| {
        if ui.button("Dopisz").clicked() {
            let no: u32 = state.edit_no.trim().parse().unwrap_or(state.next_no);
            let date = state.edit_date.trim().to_string();
            let nums = state.picked.clone();
            if !nums.is_empty() {
                state.store_mut().upsert(mp_core::Draw::new(no, date, nums, None));
                state.status = format!("Dopisano losowanie nr {}.", no);
                state.save();
                state.picked.clear();
                state.next_no = state.store().next_no();
                state.edit_no = state.next_no.to_string();
            } else {
                state.status = "Zaznacz liczby w siatce.".into();
            }
        }
        if ui.button("Aktualizuj").clicked() {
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
                    state.next_no = state.store().next_no();
                }
                Err(e) => state.status = format!("Aktualizacja nieudana: {}", e),
            }
        }
        if ui.button("Edytuj").clicked() {
            let no: u32 = state.edit_no.trim().parse().unwrap_or(0);
            let nums = state.picked.clone();
            if no > 0 && !nums.is_empty() {
                let date = state.edit_date.trim().to_string();
                state.store_mut().upsert(mp_core::Draw::new(no, date, nums, None));
                state.status = format!("Zapisano zmiany w losowaniu nr {}.", no);
                state.save();
                state.picked.clear();
            } else {
                state.status = "Podaj nr losowania i zaznacz liczby.".into();
            }
        }
        if ui.button("Zapisz do pliku").clicked() {
            state.save();
        }
        if ui.button("RESET").clicked() {
            state.picked.clear();
            state.status = "Wyczyszczono zaznaczenia.".into();
        }
        if ui.button("Wczytaj z pliku...").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("Pliki tekstowe", &["txt", "csv"])
                .add_filter("Bazy JSON", &["json"])
                .pick_file()
            {
                let _ = load_any(state, &p);
                state.next_no = state.store().next_no();
            }
        }
        if ui.button("Zamknij").clicked() {
            *screen = Screen::Menu;
        }
    });
    ui.separator();

    // ---- tabela losowań (z zaznaczeniem do edycji) ----
    let mut del_no: Option<u32> = None;
    let mut edit_pick: Option<u32> = None;
    super::scroll(ui, |ui| {
        let store = state.store();
        egui::Grid::new("draws").striped(true).show(ui, |ui| {
            ui.strong("Nr");
            ui.strong("Data");
            ui.strong("Liczby");
            ui.strong("");
            ui.end_row();
            for d in store.draws.iter().rev().take(300) {
                ui.monospace(format!("{}", d.no));
                ui.monospace(if d.date.is_empty() { "-".into() } else { d.date.clone() });
                ui.monospace(numbers_str(&d.numbers));
                let no = d.no;
                if ui.small_button("edytuj").clicked() {
                    edit_pick = Some(no);
                }
                if ui.small_button("usuń").clicked() {
                    del_no = Some(no);
                }
                ui.end_row();
            }
        });
    });

    if let Some(no) = edit_pick {
        if let Some(d) = state.store().draws.iter().find(|x| x.no == no).cloned() {
            state.picked = d.numbers.clone();
            state.edit_no = d.no.to_string();
            state.edit_date = d.date.clone();
            state.status = format!("Wczytano losowanie nr {} do edycji — zaznacz poprawne liczby i kliknij Edytuj.", no);
        }
    }
    if let Some(no) = del_no {
        state.store_mut().remove_no(no);
        state.status = format!("Usunięto losowanie nr {}.", no);
    }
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
