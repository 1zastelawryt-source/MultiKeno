//! Wspólna infrastruktura ekranów analiz: parametry, zadania w tle, wyniki.

pub mod analyses;
pub mod kalkulatory;
pub mod losowania;
pub mod menu;

use crate::job::Job;
use eframe::egui::{self, Ui};
use mp_core::analyze::combos::SetStats;
use mp_core::analyze::draws::{DrawParams, ParamStats, SimilarDraw};
use mp_core::analyze::sets::{MethodResult, SetTestResult, SetTrend, Sys3Result, TensResult};
use mp_core::analyze::singles::{GroupedRow, NumberRow};
use mp_core::payouts::CostResult;
use mp_core::sysgen::System;

/// Wynik analizy — opakowanie wszystkich typów wyników.
pub enum R {
    Numbers(Vec<NumberRow>, u32),
    /// Mapa rozkładu (Analiza 05): (nr, data, maska) × kolumn, suma kolumn, maska wyróżnionych, max liczba
    Map(Vec<(u32, String, u128)>, Vec<u32>, u128, u8),
    NumbersGaps(Vec<NumberRow>, Vec<(u32, u32)>),
    Occur(SetStats, Vec<(u32, String, u32)>, Vec<u32>),
    Similar(Vec<SimilarDraw>, Vec<u32>),
    Ranking(Vec<SetStats>),
    /// Ranking z rozkładem trafień w następnym losowaniu (07/08):
    /// (wiersze, histogram trafień 0..=k, info o losowaniu następnym)
    RankHits(Vec<SetStats>, Vec<u32>, Option<(u32, String)>),
    /// Ranking pojedynczych liczb (06): (wiersze, trafione w następnym losowaniu, N, info o losowaniu)
    RankNumbers(Vec<NumberRow>, u32, u32, Option<(u32, String)>),
    Sys3(Sys3Result),
    Tens(TensResult),
    SetTest(SetTestResult),
    Params(Vec<DrawParams>, ParamStats),
    Methods(Vec<MethodResult>),
    TrendNum(Vec<u32>, Vec<(u32, u32)>, Vec<(u32, u32)>),
    SetTrend(SetTrend),
    Pyramid(Vec<mp_core::analyze::combos::PyramidRow>),
    After(Vec<(u8, u32)>),
    Grouped(Vec<GroupedRow>),
    System(System, Vec<Vec<u8>>, (bool, u64, u64)),
    Cost(CostResult),
    Text(String),
}

/// Wspólny stan UI jednej analizy (parametry w polach tekstowych —
/// jak w oryginale, zapamiętywane per analiza).
pub struct AnalysisUI {
    pub from: String,
    pub to: String,
    pub nums: String,
    pub text: String,
    pub crit: usize,
    pub desc: bool,
    pub e1: String,
    pub e2: String,
    pub e3: String,
    pub job: Option<Job<R>>,
    pub result: Option<R>,
    /// widok wyniku: 0 = podsumowanie, 1 = Rozkład, 2 = Rozkład 2
    pub view: usize,
    /// wybrana liczba (drilldown w analizie 01)
    pub picked: Option<u8>,
    /// filtry "znajdź o zadanych kryteriach" (min/max wystąpień, max przerwa, bieżąca przerwa)
    pub f1: String,
    pub f2: String,
    pub f3: String,
    pub f4: String,
    /// przeskok do innej analizy (np. Analiza 01 z Analizy 06)
    pub jump: Option<u8>,
    /// tryb analizy: 0 = wszystkie liczby, 1 = własny zbiór, 2 = tylko sąsiednie
    pub mode: usize,
    /// proponowane liczby do skreślenia (analiza 09)
    pub prop: Vec<u8>,
}

impl AnalysisUI {
    pub fn new() -> AnalysisUI {
        AnalysisUI {
            from: "1".into(),
            to: "999999".into(),
            nums: String::new(),
            text: String::new(),
            crit: 0,
            desc: true,
            e1: "0".into(),
            e2: "0".into(),
            e3: "10".into(),
            job: None,
            result: None,
            view: 0,
            picked: None,
            f1: "0".into(),
            f2: "999".into(),
            f3: "0".into(),
            f4: "999".into(),
            jump: None,
            mode: 0,
            prop: Vec::new(),
        }
    }

    pub fn has_job(&self) -> bool {
        self.job.is_some()
    }

    pub fn poll_result(&mut self) -> bool {
        if let Some(j) = &self.job {
            if let Some(r) = j.poll() {
                self.result = Some(r);
                self.job = None;
                return true;
            }
        }
        false
    }

    pub fn job_cancel(&mut self) {
        self.job = None;
    }

    #[allow(dead_code)]
    pub fn take_result(&mut self) -> Option<R> {
        self.result.take()
    }

    /// Uruchamia obliczenie w tle.
    pub fn run<F: FnOnce() -> R + Send + 'static>(&mut self, f: F) {
        self.result = None;
        self.picked = None;
        self.view = 0;
        self.job = Some(Job::spawn(f));
    }
}

/// Pomocnicze: wybór gry (przełącznik w Losowania).
pub fn game_selector(ui: &mut Ui, state: &mut crate::state::AppState) {
    egui::ComboBox::from_id_salt("gra")
        .selected_text(state.game.label())
        .show_ui(ui, |ui| {
            for g in [
                mp_core::model::GameKind::MultiMulti,
                mp_core::model::GameKind::MiniLotto,
                mp_core::model::GameKind::Lotto,
                mp_core::model::GameKind::LottoPlus,
                mp_core::model::GameKind::Keno,
                mp_core::model::GameKind::Kaskada,
                mp_core::model::GameKind::EkstraPensja,
                mp_core::model::GameKind::EkstraPremia,
                mp_core::model::GameKind::Eurojackpot,
                mp_core::model::GameKind::Szybkie600,
            ] {
                let label = g.label().to_string();
                if ui.selectable_value(&mut state.game, g, &label).changed() {
                    state.set_game(g);
                }
            }
        });
}

/// Wspólny pasek zakresu losowań + przycisk Oblicz.
pub fn range_bar(ui: &mut Ui, a: &mut AnalysisUI, compute_label: &str) -> bool {
    ui.horizontal(|ui| {
        ui.label("Zakres losowań od:");
        ui.text_edit_singleline(&mut a.from).on_hover_text("numer losowania");
        ui.label("do:");
        ui.text_edit_singleline(&mut a.to);
        let from: u32 = a.from.trim().parse().unwrap_or(1);
        let to: u32 = a.to.trim().parse().unwrap_or(u32::MAX);
        let _ = (from, to);
        ui.add_enabled(!a.has_job(), egui::Button::new(egui::RichText::new(compute_label).strong())).clicked()
    })
    .inner
}

/// Parser liczb po przecinku (u8).
pub fn parse_nums(s: &str) -> Vec<u8> {
    s.split([',', ';', ' ', '\n'])
        .filter_map(|t| t.trim().parse::<u8>().ok())
        .collect()
}

/// Tabela wyników w przewijanym obszarze.
pub fn scroll<F: FnOnce(&mut Ui)>(ui: &mut Ui, f: F) {
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, f);
}
