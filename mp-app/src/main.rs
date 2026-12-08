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
    theme_set: bool,
    fetch: Option<job::Job<FetchMsg>>,
    fetched_once: bool,
}

enum FetchMsg {
    Done(String, mp_core::DrawStore, usize),
    Fail(String),
}

impl Default for App {
    fn default() -> Self {
        Self {
            state: AppState::new(),
            screen: Screen::Menu,
            aui: ui::AnalysisUI::new(),
            theme_set: false,
            fetch: None,
            fetched_once: false,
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
        // ciemny motyw jak w oryginalnym MultiPairs (czarne tło, żółte akcenty)
        if !self.theme_set {
            self.theme_set = true;
            ctx.set_visuals(dark_visuals());
        }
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
                if self.aui.has_job() {
                    ui.spinner();
                }
                ui.label(egui::RichText::new(format!("v1.7  {}", self.state.status)).small().color(egui::Color32::from_gray(160)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("MultiPairs @ {} ({}/{})", self.state.game.label(),
                            self.state.store().config().draw_size, self.state.store().config().max_num))
                            .strong()
                            .color(egui::Color32::from_rgb(255, 200, 0)),
                    );
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.screen.clone() {
                Screen::Menu => ui::menu::show_menu(ui, &mut self.screen, &mut self.state),
                Screen::Losowania => ui::losowania::show(ui, &mut self.state, &mut self.screen),
                Screen::Kalkulatory => ui::kalkulatory::show(ui, &mut self.state),
                Screen::Analiza(n) => ui::analyses::show(ui, n, &mut self.state, &mut self.aui, &mut self.screen),
            }
        });

        // AUTOMATYCZNE pobieranie bazy przy starcie (jak wbudowana baza
        // w oryginalnym programie) — bez tego analizy nie mają danych
        if self.fetch.is_none() && !self.fetched_once && self.state.store().is_empty() {
            self.fetched_once = true;
            let st = self.state.store().clone();
            let g = self.state.game;
            self.state.status = "Pobieram wyniki z internetu... (pierwsze uruchomienie)".into();
            self.fetch = Some(job::Job::spawn(move || {
                let mut st = st;
                match mp_core::import::update_from_web(&mut st, g) {
                    Ok(n) => FetchMsg::Done(g.label().to_string(), st, n),
                    Err(e) => FetchMsg::Fail(e),
                }
            }));
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Some(j) = &self.fetch {
            if let Some(msg) = j.poll() {
                match msg {
                    FetchMsg::Done(label, st, n) => {
                        self.state.stores.insert(label, st);
                        self.state.status = format!("Pobrano {} losowań — można liczyć analizy.", n);
                        self.state.save();
                    }
                    FetchMsg::Fail(e) => {
                        self.state.status = format!("Pobieranie nieudane: {} — użyj Losowania → Aktualizuj z internetu", e);
                    }
                }
                self.fetch = None;
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }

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
            .with_inner_size([900.0, 500.0])
            .with_min_inner_size([640.0, 420.0])
            .with_title("MultiPairs v1.7"),
        ..Default::default()
    };
    eframe::run_native("MultiPairs", opts, Box::new(|cc| {
        let v = dark_visuals();
        cc.egui_ctx.set_visuals(v);
        Ok(Box::new(App::default()))
    }))
}

/// Ciemny motyw jak w oryginalnym MultiPairs (czarne tło, żółte akcenty).
fn dark_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = egui::Color32::BLACK;
    v.window_fill = egui::Color32::BLACK;
    v.extreme_bg_color = egui::Color32::from_rgb(12, 12, 12);
    v.code_bg_color = egui::Color32::from_rgb(18, 18, 18);
    v.faint_bg_color = egui::Color32::from_rgb(20, 20, 20);
    v.hyperlink_color = egui::Color32::from_rgb(255, 200, 0);
    v.widgets.inactive.bg_fill = egui::Color32::from_rgb(35, 35, 35);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(235, 235, 235));
    v.widgets.hovered.bg_fill = egui::Color32::from_rgb(60, 60, 60);
    v.widgets.active.bg_fill = egui::Color32::from_rgb(90, 80, 0);
    v.widgets.open.bg_fill = egui::Color32::from_rgb(45, 45, 45);
    v.selection.bg_fill = egui::Color32::from_rgb(120, 100, 0);
    v
}

fn num_cpus() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(8)
}
