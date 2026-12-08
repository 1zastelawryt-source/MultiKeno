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
    ui.add_space(6.0);

    // 25 przycisków analiz: siatka 5 x 5 rozciągnięta na CAŁE dostępne pole
    let avail = ui.available_size();
    let gap = 8.0;
    // rezerwacja na rząd Kalkulatory/Losowania/MultiPairs..., KONIEC i odstępy
    let reserve = 110.0;
    let btn_w = ((avail.x - 4.0 * gap - 4.0).max(240.0)) / 5.0;
    let btn_h = (((avail.y - reserve).max(140.0)) / 5.0).min(64.0).max(24.0);

    let btn_fill = Color32::from_rgb(45, 45, 45);
    for row in 0..5 {
        ui.horizontal(|ui| {
            for col in 0..5 {
                let n = row * 5 + col + 1;
                let label = format!("Analiza {:02}", n);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(label).strong().color(Color32::from_rgb(255, 220, 90)),
                        )
                        .fill(btn_fill)
                        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(90, 90, 90)))
                        .min_size(egui::vec2(btn_w, btn_h)),
                    )
                    .on_hover_text(crate::ui::analyses::title(n as u8))
                    .clicked()
                {
                    *screen = Screen::Analiza(n as u8);
                }
            }
        });
    }
    ui.add_space(8.0);

    // rząd: Kalkulatory | Losowania | MultiPairs... — też rozciągnięty
    let row_w = (avail.x - 2.0 * gap - 4.0).max(240.0) / 3.0;
    ui.horizontal(|ui| {
        let mk = |ui: &mut Ui, label: &str| -> bool {
            ui.add(
                egui::Button::new(RichText::new(label).strong().color(Color32::from_rgb(255, 220, 90)))
                    .fill(btn_fill)
                    .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(90, 90, 90)))
                    .min_size(egui::vec2(row_w, 30.0)),
            )
            .clicked()
        };
        if mk(ui, "Kalkulatory") {
            *screen = Screen::Kalkulatory;
        }
        if mk(ui, "Losowania") {
            *screen = Screen::Losowania;
        }
        if mk(ui, "MultiPairs...") {
            state.show_about = !state.show_about;
        }
    });
    ui.add_space(10.0);

    // czerwony KONIEC — prawy dolny róg (jak w oryginale)
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
        if ui
            .add(
                egui::Button::new(RichText::new("KONIEC").strong().color(Color32::WHITE))
                    .fill(Color32::from_rgb(190, 0, 0))
                    .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(255, 90, 90)))
                    .min_size(egui::vec2(116.0, 30.0)),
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
