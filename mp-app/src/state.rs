//! Stan aplikacji: bazy losowań wszystkich gier, zapis/odczyt, ustawienia.

use crate::ui::kalkulatory::CalcState;
use mp_core::model::{DrawStore, GameDatabases, GameKind};
use std::path::PathBuf;

pub struct AppState {
    pub stores: GameDatabases,
    pub game: GameKind,
    /// ścieżka pliku bazy (obok exe)
    pub db_path: PathBuf,
    pub status: String,
    #[allow(dead_code)]
    pub edit_buf: String,
    /// zaznaczone liczby w siatce Losowania
    pub picked: Vec<u8>,
    pub edit_no: String,
    pub edit_date: String,
    pub next_no: u32,
    pub calc: CalcState,
    pub show_about: bool,
}

impl AppState {
    pub fn new() -> AppState {
        let db_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("baza.json")))
            .unwrap_or_else(|| PathBuf::from("baza.json"));
        let mut s = AppState {
            stores: GameDatabases::new(),
            game: GameKind::Keno,
            db_path,
            status: String::new(),
            edit_buf: String::new(),
            picked: Vec::new(),
            edit_no: String::new(),
            edit_date: String::new(),
            next_no: 1,
            calc: CalcState::default(),
            show_about: false,
        };
        if s.db_path.exists() {
            match mp_core::import::load_store(&s.db_path) {
                Ok(st) => {
                    s.status = format!("Wczytano bazę: {} losowań", st.len());
                    s.stores.insert(st.game.map(|g| g.label().to_string()).unwrap_or_default(), st);
                }
                Err(e) => s.status = format!("Błąd wczytywania bazy: {}", e),
            }
        } else {
            for g in [
                GameKind::MultiMulti,
                GameKind::Keno,
                GameKind::MiniLotto,
                GameKind::Lotto,
                GameKind::LottoPlus,
                GameKind::Kaskada,
                GameKind::EkstraPensja,
                GameKind::EkstraPremia,
                GameKind::Eurojackpot,
                GameKind::Szybkie600,
            ] {
                s.stores.insert(g.label().to_string(), DrawStore::new(g));
            }
        }
        s.next_no = s.stores.values().flat_map(|st| st.draws.iter().map(|d| d.no)).max().map(|m| m + 1).unwrap_or(1);
        if s.stores.get(s.game.label()).map(|st| st.next_no()).is_some() {
            // next_no per bieżącą grę
        }
        s.next_no = s.store().next_no();
        s
    }

    pub fn store(&self) -> &DrawStore {
        self.stores.get(self.game.label()).expect("baza gry istnieje")
    }

    pub fn store_mut(&mut self) -> &mut DrawStore {
        self.stores.get_mut(self.game.label()).expect("baza gry istnieje")
    }

    pub fn save(&mut self) {
        let st = self.stores.get(self.game.label()).cloned().unwrap_or_default();
        match mp_core::import::save_store(&st, &self.db_path) {
            Ok(()) => self.status = format!("Zapisano bazę: {}", self.db_path.display()),
            Err(e) => self.status = format!("Błąd zapisu: {}", e),
        }
    }

    #[allow(dead_code)]
    pub fn set_game(&mut self, g: GameKind) {
        self.game = g;
        if !self.stores.contains_key(g.label()) {
            self.stores.insert(g.label().to_string(), DrawStore::new(g));
        }
    }
}
