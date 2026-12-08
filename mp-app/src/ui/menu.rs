//! Ekran główny — siatka przycisków jak w oryginalnym MultiPairs:
//! Analiza 01..25, Kalkulatory, Losowania, KONIEC.

use crate::Screen;
use eframe::egui::{self, Color32, RichText, Ui};

pub fn show_menu(ui: &mut Ui, screen: &mut Screen, state: &mut crate::state::AppState) {
    ui.add_space(8.0);
    ui.centered_and_justified(|ui| {
        ui.label(RichText::new("MultiPairs").size(34.0).strong().color(Color32::from_rgb(255, 200, 0)));
    });
    ui.centered_and_justified(|ui| {
        ui.label(
            RichText::new(format!(
                "analiza wyników gier liczbowych — @ {} ({}/{})",
                state.game.label(),
                state.store().config().draw_size,
                state.store().config().max_num
            ))
            .size(14.0),
        );
    });
    ui.add_space(16.0);

    egui::Grid::new("menu_grid").num_columns(5).min_col_width(120.0).show(ui, |ui| {
        for row in 0..5 {
            for col in 0..5 {
                let n = row * 5 + col + 1;
                let label = format!("Analiza {:02}", n);
                if ui
                    .add(
                        egui::Button::new(RichText::new(label).strong())
                            .min_size(egui::vec2(120.0, 34.0)),
                    )
                    .clicked()
                {
                    *screen = Screen::Analiza(n as u8);
                }
            }
            ui.end_row();
        }
    });
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        if ui
            .add(egui::Button::new(RichText::new("Kalkulatory").strong()).min_size(egui::vec2(140.0, 34.0)))
            .clicked()
        {
            *screen = Screen::Kalkulatory;
        }
        if ui
            .add(egui::Button::new(RichText::new("Losowania").strong()).min_size(egui::vec2(140.0, 34.0)))
            .clicked()
        {
            *screen = Screen::Losowania;
        }
    });
    ui.add_space(24.0);
    // KONIEC — czerwony, prawy dolny róg (jak w oryginale)
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Max), |ui| {
        if ui
            .add(
                egui::Button::new(RichText::new("KONIEC").strong().color(Color32::WHITE))
                    .fill(Color32::from_rgb(190, 0, 0))
                    .min_size(egui::vec2(130.0, 38.0)),
            )
            .clicked()
        {
            std::process::exit(0);
        }
    });
}
