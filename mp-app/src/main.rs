//! MultiPairs — aplikacja Windows do analizy wyników gier liczbowych.
//! Nowoczesny odpowiednik klasycznego programu MultiPairs: interfejs
//! z przyciskami Analiza 01–25, Kalkulatory, Losowania, KONIEC.

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod job;
mod state;
mod ui;

use eframe::egui;
use state::AppState;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Screen {
    Menu,
    Losowania,
    Analiza(u8),
    Kalkulatory,
}

pub struct App {
    state: AppState,
    screen: Screen,
    aui: ui::AnalysisUI,
}

impl Default for App {
    fn default() -> Self {
        Self {
            state: AppState::new(),
            screen: Screen::Menu,
            aui: ui::AnalysisUI::new(),
        }
    }
}

impl App {
    fn back_to_menu(&mut self) {
        self.screen = Screen::Menu;
        self.aui.job_cancel();
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // odpytywanie zadań w tle — jeśli trwa obliczenie, odświeżaj UI
        let running = self.aui.has_job();
        if running {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.colored_label(egui::Color32::from_rgb(255, 200, 0), egui::RichText::new("MultiPairs").heading().strong());
                ui.label(
                    egui::RichText::new(format!("@ {} ({}/{})", self.state.game.label(),
                        self.state.store().config().draw_size, self.state.store().config().max_num))
                        .strong(),
                );
                ui.separator();
                let n = self.state.store().len();
                if n > 0 {
                    let last = self.state.store().draws.last().unwrap();
                    ui.label(format!("baza: {} losowań, ostatnie: {} ({})", n, last.no, if last.date.is_empty() { "-" } else { &last.date }));
                } else {
                    ui.label("baza pusta — wczytaj losowania w module Losowania");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.selectable_value(&mut self.screen, Screen::Losowania, "Losowania");
                    ui.selectable_value(&mut self.screen, Screen::Kalkulatory, "Kalkulatory");
                    if ui.button(egui::RichText::new("MENU").strong()).clicked() {
                        self.back_to_menu();
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("bottom").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.state.status).small());
                if self.aui.has_job() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spinner();
                        ui.label("Obliczanie...");
                    });
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.screen.clone() {
                Screen::Menu => ui::menu::show_menu(ui, &mut self.screen, &mut self.state),
                Screen::Losowania => ui::losowania::show(ui, &mut self.state, &mut self.screen),
                Screen::Kalkulatory => ui::kalkulatory::show(ui, &mut self.state),
                Screen::Analiza(n) => ui::analyses::show(ui, n, &mut self.state, &mut self.aui),
            }
        });

        if self.aui.poll_result() {
            self.state.status = "Obliczenia zakończone.".into();
            ctx.request_repaint();
        }
    }
}

fn main() -> eframe::Result {
    let _ = rayon::ThreadPoolBuilder::new().num_threads(num_cpus()).build_global();
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 600.0])
            .with_title("MultiPairs — analiza wyników gier liczbowych"),
        ..Default::default()
    };
    eframe::run_native("MultiPairs", opts, Box::new(|_| Ok(Box::new(App::default()))))
}

fn num_cpus() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(8)
}
