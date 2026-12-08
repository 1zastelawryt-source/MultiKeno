//! Ekran główny — siatka przycisków jak w oryginalnym MultiPairs:
//! Analiza 01..25 (5 x 5), Kalkulatory, Losowania, MultiPairs...,
//! czerwony KONIEC w prawym dolnym rogu.

use crate::Screen;
use eframe::egui::{self, Color32, RichText, Ui};

pub fn show_menu(ui: &mut Ui, screen: &mut Screen, state: &mut crate::state::AppState) {
    // żółty nagłówek jak w oryginale
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
            ui.label(RichText::new("MultiPairs").size(24.0).strong().color(Color32::from_rgb(255, 200, 0)));
            ui.label(RichText::new("analiza wyników gier liczbowych").size(11.0).color(Color32::from_gray(180)));
        });
    });

    let avail = ui.available_size();
    // wysokość zarezerwowana na nagłówek, rząd dolny i KONIEC
    let reserve = 96.0;
    let grid_h = (avail.y - reserve).max(150.0);
    let row_h = grid_h / 5.0;

    let btn_fill = Color32::from_rgb(45, 45, 45);

    // 25 przycisków: 5 wierszy x 5 równych kolumn wypełniających całe pole
    for row in 0..5 {
        ui.add_space(2.0);
        ui.columns(5, |cols| {
            for (col, cui) in cols.iter_mut().enumerate() {
                let n = row * 5 + col + 1;
                let label = format!("Analiza {:02}", n);
                let size = cui.available_size();
                if cui
                    .add(
                        egui::Button::new(
                            RichText::new(label).strong().color(Color32::from_rgb(255, 220, 90)),
                        )
                        .fill(btn_fill)
                        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(90, 90, 90)))
                        .min_size(egui::vec2(size.x, row_h)),
                    )
                    .on_hover_text(crate::ui::analyses::title(n as u8))
                    .clicked()
                {
                    *screen = Screen::Analiza(n as u8);
                }
            }
        });
    }
    ui.add_space(4.0);

    // rząd: Kalkulatory | Losowania | MultiPairs... — 3 równe kolumny
    ui.columns(3, |cols| {
        let items = ["Kalkulatory", "Losowania", "MultiPairs..."];
        let actions = [
            Some(Screen::Kalkulatory),
            Some(Screen::Losowania),
            None,
        ];
        for (i, cui) in cols.iter_mut().enumerate() {
            let size = cui.available_size();
            if cui
                .add(
                    egui::Button::new(RichText::new(items[i]).strong().color(Color32::from_rgb(255, 220, 90)))
                        .fill(btn_fill)
                        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(90, 90, 90)))
                        .min_size(egui::vec2(size.x, 28.0)),
                )
                .clicked()
            {
                match &actions[i] {
                    Some(scr) => *screen = scr.clone(),
                    None => state.show_about = !state.show_about,
                }
            }
        }
    });
    ui.add_space(8.0);

    // czerwony KONIEC — prawy dolny róg (jak w oryginale)
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
        if ui
            .add(
                egui::Button::new(RichText::new("KONIEC").strong().color(Color32::WHITE))
                    .fill(Color32::from_rgb(190, 0, 0))
                    .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(255, 90, 90)))
                    .min_size(egui::vec2(116.0, 28.0)),
            )
            .clicked()
        {
            std::process::exit(0);
        }
    });

// okno "MultiPairs..." — informacje o programie (jak w oryginale)
    if state.show_about {
        egui::Window::new("MultiPairs...")
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.label(RichText::new("MultiPairs").strong().color(Color32::from_rgb(255, 200, 0)));
                ui.label("Analiza wyników gier liczbowych — wszystkie gry, 25 analiz,");
                ui.label("kalkulatory, losowania, aktualizacja wyników z internetu.");
                ui.add_space(6.0);
                ui.label("Wersja 1.3  •  silnik: Rust (pełna równoległość, wszystkie rdzenie CPU)");
                ui.add_space(4.0);
                if ui.button("Zamknij").clicked() {
                    state.show_about = false;
                }
            });
    }
}
