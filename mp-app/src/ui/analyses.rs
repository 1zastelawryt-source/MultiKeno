//! Ekrany analiz 01–25. Każda analiza: parametry (zakres losowań, liczby,
//! kryteria) + obliczenie w tle na wszystkich rdzeniach + tabela wyników.

use super::{parse_nums, range_bar, scroll, AnalysisUI, R};
use crate::state::AppState;
use eframe::egui::{self, RichText, Ui};

pub fn show(ui: &mut Ui, n: u8, state: &mut AppState, a: &mut AnalysisUI, screen: &mut crate::Screen) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Analiza {:02}", n)).heading());
        ui.separator();
        ui.label(title(n));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // jak w oryginale: Zapisz do pliku | Zamknij
            if ui.button("Zamknij").clicked() {
                *screen = crate::Screen::Menu;
            }
            if ui.add_enabled(a.result.is_some(), egui::Button::new("Zapisz do pliku")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("analiza_{:02}.txt", n))
                    .save_file()
                {
                    match a.result.as_ref().map(format_result_text) {
                        Some(txt) => {
                            if let Err(e) = std::fs::write(&path, txt) {
                                state.status = format!("Błąd zapisu: {}", e);
                            } else {
                                state.status = format!("Zapisano: {}", path.display());
                            }
                        }
                        None => state.status = "Brak wyniku do zapisania.".into(),
                    }
                }
            }
        });
    });
    ui.separator();

    let mut compute = false;
    match n {
        1 => a01(ui, a, &mut compute),
        2 | 3 => a02_03(ui, a, &mut compute, n),
        4 => a04(ui, a, &mut compute),
        5 => a05(ui, a, &mut compute),
        6 => a06(ui, a, &mut compute),
        7 | 8 => a07_08(ui, a, &mut compute, n),
        9 => a09(ui, a, &mut compute, state),
        10 => a10(ui, a, &mut compute),
        11 => a11(ui, a, &mut compute),
        12 => a12(ui, a, &mut compute),
        13 => a13(ui, a, &mut compute),
        14 => a14(ui, a, &mut compute),
        15 => a15(ui, a, &mut compute),
        16 | 17 => a16_17(ui, a, &mut compute, n),
        18 => a18(ui, a, &mut compute),
        19 => a19(ui, a, &mut compute),
        20 => a20(ui, a, &mut compute),
        21 => a21(ui, a, &mut compute),
        22 => a22(ui, a, &mut compute),
        23 => a23(ui, a, &mut compute),
        24 => a24(ui, a, &mut compute),
        25 => a25(ui, a, &mut compute),
        _ => {}
    }

    if compute {
        run_analysis(n, state, a);
    }

    if let Some(res) = a.result.take() {
        render_result(ui, &res, a);
        a.result = Some(res);
    } else if a.has_job() {
        ui.add_space(10.0);
        ui.spinner();
        ui.label("Obliczanie (wszystkie rdzenie CPU)...");
    }

    // przeskok do innej analizy (przyciski „Analiza 01/02/03” w wynikach 06–08)
    if let Some(j) = a.jump.take() {
        *screen = crate::Screen::Analiza(j);
    }
}

pub fn title(n: u8) -> &'static str {
    match n {
        1 => "Wystąpienia pojedynczych liczb",
        2 => "Wystąpienia pary liczb",
        3 => "Wystąpienia trójki liczb",
        4 => "Podobne losowania",
        5 => "Mapa rozkładu liczb",
        6 => "Sortowanie pojedynczych liczb + TESTER",
        7 => "Sortowanie par liczb",
        8 => "Sortowanie trójek liczb",
        9 => "Liczby do systemu 3-skreśleniowego (16 piątek)",
        10 => "Dziesiątka na następne losowanie i pewniaki",
        11 => "Testowanie zestawu liczb własnych",
        12 => "Testowanie losowań (parametry)",
        13 => "Szukanie najlepszej metody typowania liczb",
        14 => "Trendy występowania liczb",
        15 => "Trendy występowania zestawów liczb",
        16 => "Analiza czwórek liczb",
        17 => "Analiza piątek liczb",
        18 => "Piramida z dowolnej ilości liczb",
        19 => "Analiza 6-tek, 7-mek, a nawet 10-tek",
        20 => "Sortowanie zestawów liczb",
        21 => "Liczby padające po innych liczbach",
        22 => "Grupowanie liczb co x losowań",
        23 => "Przerwy w występowaniu liczb",
        24 => "Tworzenie systemów",
        25 => "Testowanie kosztów gry",
        _ => "",
    }
}

// --------------------------- definicje ekranów ---------------------------

fn nums_field(ui: &mut Ui, a: &mut AnalysisUI, label: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.text_edit_singleline(&mut a.nums);
    });
}

fn crit_combo(ui: &mut Ui, a: &mut AnalysisUI, items: &[&str]) -> usize {
    egui::ComboBox::from_id_salt("kryterium")
        .selected_text(items[a.crit % items.len()])
        .show_ui(ui, |ui| {
            for (i, it) in items.iter().enumerate() {
                ui.selectable_value(&mut a.crit, i, *it);
            }
        });
    a.crit % items.len()
}

fn a01(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Ilość wystąpień poszczególnych liczb. Kliknij w wybrany numer, aby uzyskać więcej informacji.");
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a02_03(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool, n: u8) {
    ui.label(if n == 2 {
        "Analiza wystąpień pary liczb — podaj dwie liczby i zakres trafień (Szukaj pomiędzy)."
    } else {
        "Analiza wystąpień trójki liczb — podaj trzy liczby i zakres trafień (Szukaj pomiędzy)."
    });
    ui.horizontal(|ui| {
        ui.label(if n == 2 { "Liczba1, Liczba2:" } else { "Liczba1, Liczba2, Liczba3:" });
        ui.text_edit_singleline(&mut a.nums);
        ui.label("Szukaj pomiędzy:");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("-");
        ui.text_edit_singleline(&mut a.e2);
        if a.e1.trim().is_empty() { a.e1 = "2".into(); }
        if a.e2.trim().is_empty() { a.e2 = if n == 2 { "2".into() } else { "3".into() }; }
    });
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
    // przyciski widoków jak w oryginale
    ui.horizontal(|ui| {
        ui.selectable_value(&mut a.view, 0, "Wynik");
        ui.selectable_value(&mut a.view, 1, "Rozkład");
        ui.selectable_value(&mut a.view, 2, "Rozkład 2");
    });
}

fn a04(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Podobne losowania — szukaj losowań, w których pokryły się liczby z losowaniem bazowym.");
    ui.horizontal(|ui| {
        ui.label("Podaj numer losowania:");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("Szukaj losowań, w których pokryło się od:");
        ui.text_edit_singleline(&mut a.e2);
        ui.label("do:");
        ui.text_edit_singleline(&mut a.e3);
        ui.label("wylosowanych liczb");
    });
    if a.e2.trim().is_empty() { a.e2 = "11".into(); }
    if a.e3.trim().is_empty() { a.e3 = "20".into(); }
    if range_bar(ui, a, "Znajdź") {
        *compute = true;
    }
    ui.horizontal(|ui| {
        ui.selectable_value(&mut a.view, 0, "Wynik");
        ui.selectable_value(&mut a.view, 1, "Rozkład");
        ui.selectable_value(&mut a.view, 2, "Rozkład 2");
    });
}

fn a05(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Rozkład liczb — mapa: losowania × liczby (wyróżnione liczby na żółto).");
    ui.horizontal(|ui| {
        ui.label("Wyróżnione liczby:");
        ui.text_edit_singleline(&mut a.nums);
        ui.label("co:");
        ui.text_edit_singleline(&mut a.e3);
        ui.label("losowań (krok próbki)");
    });
    if a.e3.trim().is_empty() { a.e3 = "1".into(); }
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
    ui.horizontal(|ui| {
        ui.checkbox(&mut a.desc, "Kolor on/off");
        ui.label("(użyj rangebar do zmiany wielkości: zawęź zakres)");
    });
}

fn a06(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Sortowanie pojedynczych liczb:");
    ui.horizontal(|ui| {
        ui.label("Ilość oczekiwanych wyników:");
        ui.text_edit_singleline(&mut a.e3);
    });
    ui.horizontal(|ui| {
        ui.label("Wybierz rodzaj sortowania:");
        crit_combo(ui, a, &["Ilość wystąpień", "Max przerwa", "Bieżąca przerwa", "Max przerwa - bieżąca", "Max seria wystąpień"]);
        ui.selectable_value(&mut a.desc, true, "Malejąco");
        ui.selectable_value(&mut a.desc, false, "Rosnąco");
    });
    ui.label("Znajdź o zadanych kryteriach:");
    ui.horizontal(|ui| {
        ui.label("wystąpień od:");
        ui.text_edit_singleline(&mut a.f1);
        ui.label("do:");
        ui.text_edit_singleline(&mut a.f2);
        ui.label("  bieżąca przerwa od:");
        ui.text_edit_singleline(&mut a.f3);
        ui.label("do:");
        ui.text_edit_singleline(&mut a.f4);
    });
    if range_bar(ui, a, "Sortuj") {
        *compute = true;
    }
}

fn a07_08(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool, n: u8) {
    ui.label(format!("Sortowanie {} liczb:", if n == 7 { "par" } else { "trójek" }));
    ui.horizontal(|ui| {
        ui.label("Ilość oczekiwanych wyników:");
        ui.text_edit_singleline(&mut a.e3);
        ui.label("Wybierz rodzaj sortowania:");
        crit_combo(ui, a, &["Ilość wystąpień", "Max przerwa", "Bieżąca przerwa", "Max przerwa - bieżąca", "Max seria wystąpień"]);
        ui.selectable_value(&mut a.desc, true, "Malejąco");
        ui.selectable_value(&mut a.desc, false, "Rosnąco");
    });
    ui.label("Znajdź o zadanych kryteriach:");
    ui.horizontal(|ui| {
        ui.label("wystąpień od:");
        ui.text_edit_singleline(&mut a.f1);
        ui.label("do:");
        ui.text_edit_singleline(&mut a.f2);
        ui.label("  bieżąca przerwa od:");
        ui.text_edit_singleline(&mut a.f3);
        ui.label("do:");
        ui.text_edit_singleline(&mut a.f4);
    });
    ui.horizontal(|ui| {
        ui.label("Analizuj na:");
        let modes = ["wszystkich liczbach", "zestawie liczb własnych", "tylko liczbach sąsiednich"];
        egui::ComboBox::from_id_salt("tryb_analizy")
            .selected_text(modes[a.mode % 3])
            .show_ui(ui, |ui| {
                for (i, m) in modes.iter().enumerate() {
                    ui.selectable_value(&mut a.mode, i, *m);
                }
            });
        if a.mode % 3 == 1 {
            ui.label("Liczby własne:");
            ui.text_edit_singleline(&mut a.nums);
        }
    });
    if range_bar(ui, a, "Sortuj") {
        *compute = true;
    }
}

fn a09(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool, state: &mut AppState) {
    ui.label("Skuteczność 16 piątek (system 3-skreśleniowy) — po jednej piątce na linii:");
    ui.add(egui::TextEdit::multiline(&mut a.text).desired_rows(5).desired_width(600.0));
    ui.horizontal(|ui| {
        ui.label("Szukaj pomiędzy:");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("-");
        ui.text_edit_singleline(&mut a.e2);
        ui.label("trafień");
        if ui.button("Wczytaj zestawy...").clicked() {
            if let Some(p) = rfd::FileDialog::new().add_filter("Pliki tekstowe", &["txt", "csv"]).pick_file() {
                match std::fs::read_to_string(&p) {
                    Ok(t) => a.text = t,
                    Err(e) => state.status = format!("Błąd odczytu: {}", e),
                }
            }
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Proponowane liczby do skreślenia").clicked() {
            a.prop = worst_numbers(&*state, a, 3);
        }
        if ui.button("LOSOWY").clicked() {
            let max = state.store().config().max_num;
            let mut rng = std::collections::hash_map::RandomState::new();
            let _ = &mut rng;
            use std::time::{SystemTime, UNIX_EPOCH};
            let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos() as u64 ^ (std::process::id() as u64);
            let mut x = seed | 1;
            let mut picked = std::collections::HashSet::new();
            while picked.len() < 3 {
                x ^= x << 13; x ^= x >> 7; x ^= x << 17;
                picked.insert((x % max as u64) as u8 + 1);
            }
            let mut v: Vec<u8> = picked.into_iter().collect();
            v.sort();
            a.prop = v;
        }
        if !a.prop.is_empty() {
            ui.label(format!("Proponowane liczby do skreślenia: {}", a.prop.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(", ")));
        }
    });
    if range_bar(ui, a, "Testuj") {
        *compute = true;
    }
}

fn worst_numbers(state: &AppState, a: &AnalysisUI, k: usize) -> Vec<u8> {
    let (from, to) = range_of(state, a);
    let draws = state.store().range(from, to);
    let max = state.store().config().max_num;
    let mut cnt = vec![0u32; max as usize + 1];
    for d in draws {
        for &n in &d.numbers {
            cnt[n as usize] += 1;
        }
    }
    let mut idx: Vec<u8> = (1..=max).collect();
    idx.sort_by_key(|&n| (cnt[n as usize], n));
    idx.truncate(k);
    let mut v = idx;
    v.sort();
    v
}

fn a10(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Test dziesiątki liczb + ranking pewniaków (liczby o najdłuższej przerwie).");
    nums_field(ui, a, "Dziesiątka (10 liczb):");
    if range_bar(ui, a, "Testuj") {
        *compute = true;
    }
}

fn a11(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Testowanie zestawu (do 20 liczb) z kryterium „szukaj pomiędzy”.");
    nums_field(ui, a, "Liczby zestawu:");
    ui.horizontal(|ui| {
        ui.label("Szukaj trafień od:");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("do:");
        ui.text_edit_singleline(&mut a.e2);
    });
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a12(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Parametry losowań: suma, parzyste, niskie/wysokie, powtórzenia, rozkład.");
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a13(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Porównanie metod typowania (hot / cold / gap) w symulacji historycznej.");
    ui.horizontal(|ui| {
        ui.label("Skreśleń na typowanie:");
        ui.text_edit_singleline(&mut a.e3);
        ui.label("Okno rankingu (losowań):");
        ui.text_edit_singleline(&mut a.e2);
    });
    if range_bar(ui, a, "Symuluj") {
        *compute = true;
    }
}

fn a14(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Trendy jednej liczby: sekwencja przerw, histogram, powtarzające się przerwy.");
    nums_field(ui, a, "Liczba:");
    if range_bar(ui, a, "Analizuj") {
        *compute = true;
    }
}

fn a15(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Trendy zestawu: sekwencja trafień i powtarzające się wzorce.");
    nums_field(ui, a, "Liczby zestawu:");
    ui.horizontal(|ui| {
        ui.label("Długość wzorca:");
        ui.text_edit_singleline(&mut a.e3);
        ui.label("Min. trafień w serii:");
        ui.text_edit_singleline(&mut a.e1);
    });
    if range_bar(ui, a, "Analizuj") {
        *compute = true;
    }
}

fn a16_17(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool, n: u8) {
    ui.label(format!("Ranking {} wg wystąpień w losowaniach (kryteria: wystąpienia, seria, przerwa).", if n == 16 { "czwórek" } else { "piątek" }));
    ui.horizontal(|ui| {
        ui.label("Kryterium:");
        crit_combo(ui, a, &["wystąpienia", "max seria", "aktualna przerwa"]);
        ui.checkbox(&mut a.desc, "malejąco");
        ui.label("Min. wystąpień:");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("Limit wyników:");
        ui.text_edit_singleline(&mut a.e3);
    });
    ui.label("Własny zbiór liczb (opcjonalnie, przyspiesza):");
    ui.text_edit_singleline(&mut a.nums);
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a18(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Piramida: rozszerzanie zbioru startowego o najczęściej współwystępujące liczby.");
    nums_field(ui, a, "Liczby startowe:");
    ui.horizontal(|ui| {
        ui.label("Rozbuduj do liczby skreśleń:");
        ui.text_edit_singleline(&mut a.e3);
    });
    if range_bar(ui, a, "Buduj piramidę") {
        *compute = true;
    }
}

fn a19(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Ranking układów 6–10 liczb. UWAGA: na wszystkich liczbach zbiory wyników są ogromne — podaj własny zbiór (np. 20–30 najczęstszych liczb), by liczyć szybko.");
    ui.horizontal(|ui| {
        ui.label("Wielkość układu (6–10):");
        ui.text_edit_singleline(&mut a.e3);
        ui.label("Min. wystąpień:");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("Limit wyników:");
        ui.text_edit_singleline(&mut a.e2);
        ui.checkbox(&mut a.desc, "malejąco");
    });
    ui.label("Własny zbiór liczb:");
    ui.text_edit_singleline(&mut a.nums);
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a20(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Sortowanie zestawów liczb (jeden zestaw na linię) wg kryteriów.");
    ui.horizontal(|ui| {
        ui.label("Kryterium:");
        crit_combo(ui, a, &["wystąpienia", "max seria", "aktualna przerwa"]);
        ui.checkbox(&mut a.desc, "malejąco");
    });
    ui.add(egui::TextEdit::multiline(&mut a.text).desired_rows(6).desired_width(600.0));
    if range_bar(ui, a, "Sortuj") {
        *compute = true;
    }
}

fn a21(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Liczby padające w losowaniu następującym po wystąpieniu wybranej liczby.");
    nums_field(ui, a, "Liczba:");
    if range_bar(ui, a, "Analizuj") {
        *compute = true;
    }
}

fn a22(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Grupowanie losowań w bloki po x losowań: wystąpienia i wzorce blokowe.");
    ui.horizontal(|ui| {
        ui.label("Blok (x losowań):");
        ui.text_edit_singleline(&mut a.e3);
    });
    if range_bar(ui, a, "Grupuj") {
        *compute = true;
    }
}

fn a23(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Przerwy wszystkich liczb + histogram przerw wybranej liczby.");
    nums_field(ui, a, "Liczba (do histogramu, opcjonalnie):");
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a24(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Tworzenie systemów: pełnych i skróconych (gwarancja t trafień przy m trafnych z n), z podstawianiem Twoich liczb.");
    nums_field(ui, a, "Twoje liczby (n, po przecinku):");
    ui.horizontal(|ui| {
        ui.label("Liczb w zakładzie (k):");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("Gwarancja t (trafień w zakładzie):");
        ui.text_edit_singleline(&mut a.e2);
        ui.label("Gwarancja m (trafionych z n):");
        ui.text_edit_singleline(&mut a.e3);
    });
    if ui.button(RichText::new("Generuj system").strong()).clicked() {
        *compute = true;
    }
}

fn a25(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Testowanie kosztów gry: zestawy (linia = zakład), stawka, opcjonalna progresja (po przecinku, np. 1,2,4,8).");
    ui.add(egui::TextEdit::multiline(&mut a.text).desired_rows(4).desired_width(600.0));
    ui.horizontal(|ui| {
        ui.label("Stawka (zł):");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("Progresja (opcjonalnie):");
        ui.text_edit_singleline(&mut a.e2);
    });
    if range_bar(ui, a, "Symuluj grę") {
        *compute = true;
    }
}

// --------------------------- uruchomienie obliczeń ---------------------------

fn range_of(state: &AppState, a: &AnalysisUI) -> (u32, u32) {
    let from: u32 = a.from.trim().parse().unwrap_or(1);
    let mut to: u32 = a.to.trim().parse().unwrap_or(u32::MAX);
    if let Some(last) = state.store().draws.last() {
        if to >= last.no {
            to = last.no;
        }
    }
    (from, to)
}

fn run_analysis(n: u8, state: &AppState, a: &mut AnalysisUI) {
    let store = state.store().clone();
    let (from, to) = range_of(state, a);
    let max_num = store.config().max_num;
    let nums = parse_nums(&a.nums);
    let text = a.text.clone();
    let e1: String = a.e1.clone();
    let e2: String = a.e2.clone();
    let e3: String = a.e3.clone();
    let crit = a.crit;
    let desc = a.desc;
    let mode = a.mode;
    let f1 = a.f1.clone();
    let f2 = a.f2.clone();
    let f3 = a.f3.clone();
    let f4 = a.f4.clone();

    let job = move || -> R {
        let draws: Vec<mp_core::Draw> = store.range(from, to).to_vec();
        if draws.is_empty() {
            return R::Text(format!("Brak losowań w zakresie {}–{} — wczytaj bazę w module Losowania.", from, to));
        }
        match n {
            1 => R::Numbers(mp_core::analyze::singles::analyze_numbers(&draws, max_num, num_crit(crit), dir_of(desc)), draws.len() as u32),
            2 | 3 => {
                if nums.len() < 2 {
                    R::Text("Podaj co najmniej 2 liczby.".into())
                } else {
                    let from_h: u32 = e1.trim().parse().unwrap_or(1).max(1);
                    let to_h: u32 = e2.trim().parse().unwrap_or(nums.len() as u32).min(nums.len() as u32);
                    let (st, hist) = mp_core::analyze::combos::occurrences_between(&draws, &nums, from_h.min(to_h), from_h.max(to_h));
                    // Rozkład: zdarzenia (nr losowania, data, przerwa od poprzedniego)
                    let mask = mp_core::model::mask_of(&nums);
                    let mut events: Vec<(u32, String, u32)> = Vec::new();
                    let mut prev: Option<usize> = None;
                    for (i, d) in draws.iter().enumerate() {
                        let h = d.hits(mask);
                        if h >= from_h.min(to_h) && h <= from_h.max(to_h) {
                            let gap = match prev { Some(p) => (i - p - 1) as u32, None => 0 };
                            events.push((d.no, d.date.clone(), gap));
                            prev = Some(i);
                        }
                    }
                    R::Occur(st, events, hist)
                }
            }
            4 => {
                let base: u32 = e1.trim().parse().unwrap_or(0);
                let from_h: u32 = e2.trim().parse().unwrap_or(1);
                let to_h: u32 = e3.trim().parse().unwrap_or(20);
                let min_hits = from_h.min(to_h);
                let v = mp_core::analyze::draws::similar_draws(&draws, base, min_hits);
                let max_draw_size = store.config().draw_size as usize;
                let mut hist = vec![0u32; max_draw_size + 1];
                for x in &v {
                    let c = x.common.len();
                    if c <= max_draw_size {
                        hist[c] += 1;
                    }
                }
                R::Similar(v, hist)
            }
            5 => {
                let step: usize = e3.trim().parse().unwrap_or(1).max(1);
                let highlight = mp_core::model::mask_of(&nums);
                let sampled: Vec<(u32, String, u128)> = draws
                    .iter()
                    .rev()
                    .step_by(step)
                    .map(|d| (d.no, d.date.clone(), d.mask))
                    .collect();
                let mut sums = vec![0u32; max_num as usize + 1];
                for (_, _, mask) in &sampled {
                    for n in 1..=max_num as usize {
                        if (mask >> (n - 1)) & 1 == 1 {
                            sums[n] += 1;
                        }
                    }
                }
                R::Map(sampled, sums, highlight, max_num)
            }
            6 => {
                let rows = mp_core::analyze::singles::analyze_numbers(&draws, max_num, num_crit(crit), dir_of(desc));
                let f1v: u32 = f1.trim().parse().unwrap_or(0);
                let f2v: u32 = f2.trim().parse().unwrap_or(u32::MAX);
                let f3v: u32 = f3.trim().parse().unwrap_or(0);
                let f4v: u32 = f4.trim().parse().unwrap_or(u32::MAX);
                let n_exp: usize = e3.trim().parse().unwrap_or(10).clamp(1, 5000);
                let mut rows: Vec<_> = rows.into_iter().filter(|r| r.stats.count >= f1v && r.stats.count <= f2v && r.stats.current_gap >= f3v && r.stats.current_gap <= f4v).collect();
                rows.truncate(n_exp);
                let n_rows = rows.len() as u32;
                // trafione = liczby z top-N, które pojawiły się w następnym losowaniu po zakresie
                let mut hits = 0u32;
                if let Some(nd) = next_draw(&store, to) {
                    for r in &rows {
                        if nd.mask & (1u128 << (r.number - 1)) != 0 { hits += 1; }
                    }
                }
                let info = next_draw(&store, to).map(|d| (d.no, d.date.clone()));
                R::RankNumbers(rows, hits, n_rows, info)
            }
            7 | 8 => {
                let size = if n == 7 { 2 } else { 3 };
                let universe: Vec<u8> = if mode % 3 == 1 { nums.clone() } else { (1..=max_num).collect() };
                let limit: usize = e3.trim().parse().unwrap_or(50).clamp(1, 5000);
                let p = mp_core::analyze::combos::RankParams {
                    universe,
                    size,
                    criterion: set_crit5(crit),
                    descending: desc,
                    min_count: 1,
                    limit,
                };
                let mut r = mp_core::analyze::combos::rank_sets(&draws, &p);
                let f1v: u32 = f1.trim().parse().unwrap_or(0);
                let f2v: u32 = f2.trim().parse().unwrap_or(u32::MAX);
                let f3v: u32 = f3.trim().parse().unwrap_or(0);
                let f4v: u32 = f4.trim().parse().unwrap_or(u32::MAX);
                r.retain(|s| s.count >= f1v && s.count <= f2v && s.current_gap >= f3v && s.current_gap <= f4v);
                if mode % 3 == 2 {
                    // tylko liczby sąsiednie: zestawy z liczb kolejnych (np. 12,13)
                    r.retain(|s| s.nums.windows(2).any(|w| w[1] == w[0] + 1));
                }
                r.truncate(limit);
                // rozkład trafień top-N zestawów w następnym losowaniu po zakresie
                let mut hist = vec![0u32; size + 1];
                let info = next_draw(&store, to).map(|d| {
                    for s in &r {
                        let h = d.hits(mp_core::model::mask_of(&s.nums)).min(size as u32);
                        hist[h as usize] += 1;
                    }
                    (d.no, d.date.clone())
                });
                R::RankHits(r, hist, info)
            }
            9 => {
                let sets = mp_core::analyze::sets::parse_sets(&text);
                if sets.is_empty() {
                    R::Text("Podaj zestawy piątek (jeden na linię).".into())
                } else {
                    let from_h: u32 = e1.trim().parse().unwrap_or(3).min(5);
                    let to_h: u32 = e2.trim().parse().unwrap_or(5).min(5);
                    let mut res = mp_core::analyze::sets::system3(&draws, &sets);
                    res.good_draws.retain(|(_, best)| *best >= from_h.min(to_h) && *best <= from_h.max(to_h));
                    R::Sys3(res)
                }
            }
            10 => R::Tens(mp_core::analyze::sets::tens_and_certs(&draws, &nums, max_num, 0)),
            11 => {
                if nums.is_empty() {
                    R::Text("Podaj liczby zestawu.".into())
                } else {
                    let from_h: u32 = e1.trim().parse().unwrap_or(0);
                    let to_h: u32 = e2.trim().parse().unwrap_or(nums.len() as u32);
                    R::SetTest(mp_core::analyze::sets::test_set(&draws, &nums, from_h.min(to_h), from_h.max(to_h)))
                }
            }
            12 => {
                let p = mp_core::analyze::draws::draw_params(&draws, max_num);
                let st = mp_core::analyze::draws::param_stats(&p);
                R::Params(p, st)
            }
            13 => {
                let pick: usize = e3.trim().parse().unwrap_or(10).clamp(1, max_num as usize);
                let window: u32 = e2.trim().parse().unwrap_or(20).max(1);
                R::Methods(mp_core::analyze::sets::best_method(&draws, max_num, pick, window))
            }
            14 => {
                let num = nums.first().copied().unwrap_or(1);
                let (gaps, hist, reps) = mp_core::analyze::singles::number_trends(&draws, num);
                R::TrendNum(gaps, hist, reps)
            }
            15 => {
                let plen: usize = e3.trim().parse().unwrap_or(3).max(1);
                let minh: u32 = e1.trim().parse().unwrap_or(1).max(1);
                R::SetTrend(mp_core::analyze::sets::set_trends(&draws, &nums, plen, minh))
            }
            16 | 17 => {
                let size = if n == 16 { 4 } else { 5 };
                let universe = if nums.is_empty() { (1..=max_num).collect() } else { nums.clone() };
                let min_count: u32 = e1.trim().parse().unwrap_or(1);
                let limit: usize = e3.trim().parse().unwrap_or(500);
                let p = mp_core::analyze::combos::RankParams {
                    universe,
                    size,
                    criterion: set_crit(crit),
                    descending: desc,
                    min_count,
                    limit,
                };
                let mut r = mp_core::analyze::combos::rank_sets(&draws, &p);
                let nn = r.len().min(200);
                mp_core::analyze::combos::refine_max_gaps(&draws, &mut r[..nn]);
                R::Ranking(r)
            }
            18 => {
                let target: usize = e3.trim().parse().unwrap_or(10).clamp(nums.len().max(1), 10);
                R::Pyramid(mp_core::analyze::combos::pyramid(&draws, &nums, max_num, target))
            }
            19 => {
                let size: usize = e3.trim().parse().unwrap_or(6).clamp(6, 10);
                let universe = if nums.is_empty() { (1..=max_num).collect() } else { nums.clone() };
                if universe.len() > 40 && size >= 8 {
                    return R::Text("Podaj własny zbiór (max 40 liczb) — pełna analiza na wszystkich liczbach dla układów 8+ jest zbyt kosztowna pamięciowo.".into());
                }
                let min_count: u32 = e1.trim().parse().unwrap_or(1);
                let limit: usize = e2.trim().parse().unwrap_or(300);
                let p = mp_core::analyze::combos::RankParams {
                    universe,
                    size,
                    criterion: set_crit(crit),
                    descending: desc,
                    min_count,
                    limit,
                };
                let mut r = mp_core::analyze::combos::rank_sets(&draws, &p);
                let nn = r.len().min(100);
                mp_core::analyze::combos::refine_max_gaps(&draws, &mut r[..nn]);
                R::Ranking(r)
            }
            20 => {
                let sets = mp_core::analyze::sets::parse_sets(&text);
                if sets.is_empty() {
                    R::Text("Podaj zestawy do posortowania.".into())
                } else {
                    R::Ranking(mp_core::analyze::sets::sort_sets(&draws, &sets, set_crit(crit), desc))
                }
            }
            21 => {
                let num = nums.first().copied().unwrap_or(1);
                R::After(mp_core::analyze::singles::numbers_after(&draws, num))
            }
            22 => {
                let x: u32 = e3.trim().parse().unwrap_or(10).max(1);
                R::Grouped(mp_core::analyze::singles::group_by_blocks(&draws, max_num, x))
            }
            23 => {
                let rows = mp_core::analyze::singles::analyze_numbers(&draws, max_num, mp_core::analyze::singles::NumberCriterion::CurrentGap, dir_of(desc));
                let hist = nums.first().map(|&n| {
                    let pos = mp_core::analyze::common::positions_of(&draws, mp_core::model::mask_of(&[n]));
                    let st = mp_core::analyze::common::OccStats::from_positions(&pos, draws.len() as u32);
                    mp_core::analyze::singles::gap_histogram(&st)
                }).unwrap_or_default();
                R::NumbersGaps(rows, hist)
            }
            24 => {
                let n_count = nums.len();
                let k: usize = e1.trim().parse().unwrap_or(5).clamp(1, n_count.max(1));
                let t: usize = e2.trim().parse().unwrap_or(0);
                let m: usize = e3.trim().parse().unwrap_or(0);
                if n_count < 2 {
                    return R::Text("Podaj co najmniej 2 liczby.".into());
                }
                let sys = if t == 0 || m == 0 || t >= k || m < t {
                    mp_core::sysgen::full_system(n_count, k)
                } else {
                    mp_core::sysgen::abbreviated_system(n_count, k, t, m)
                };
                let lines = mp_core::sysgen::substitute(&nums, &sys);
                let ver = mp_core::sysgen::verify_system(&sys, 200000, 100000);
                R::System(sys, lines, ver)
            }
            25 => {
                let sets = mp_core::analyze::sets::parse_sets(&text);
                if sets.is_empty() {
                    return R::Text("Podaj zestawy do gry (jeden zakład na linię).".into());
                }
                let stake: f64 = e1.trim().replace(',', ".").parse().unwrap_or(2.5);
                let prog: Option<Vec<f64>> = if e2.trim().is_empty() {
                    None
                } else {
                    Some(e2.split([',', ' ']).filter_map(|t| t.trim().replace(',', ".").parse().ok()).collect())
                };
                let table = mp_core::payouts::PayoutTable::for_game(store.game.unwrap_or(mp_core::GameKind::Keno));
                let params = mp_core::payouts::CostParams { sets, stake, progression: prog };
                R::Cost(mp_core::payouts::test_costs(&draws, &params, &table))
            }
            _ => R::Text("Nieznana analiza.".into()),
        }
    };
    a.run(job);
}

/// 5 kryteriów sortowania jak w oryginale (analizy 06–08)
fn num_crit(crit: usize) -> mp_core::analyze::singles::NumberCriterion {
    match crit % 5 {
        0 => mp_core::analyze::singles::NumberCriterion::Occurrences,
        1 => mp_core::analyze::singles::NumberCriterion::MaxGap,
        2 => mp_core::analyze::singles::NumberCriterion::CurrentGap,
        3 => mp_core::analyze::singles::NumberCriterion::MaxGapMinusCurrent,
        _ => mp_core::analyze::singles::NumberCriterion::MaxSeries,
    }
}

fn set_crit5(crit: usize) -> mp_core::analyze::combos::SetCriterion {
    match crit % 5 {
        0 => mp_core::analyze::combos::SetCriterion::Count,
        1 => mp_core::analyze::combos::SetCriterion::MaxGap,
        2 => mp_core::analyze::combos::SetCriterion::CurrentGap,
        3 => mp_core::analyze::combos::SetCriterion::MaxGapMinusCurrent,
        _ => mp_core::analyze::combos::SetCriterion::MaxSeries,
    }
}

/// Pierwsze losowanie o numerze > to (do statystyk „Trafionych ... w następnym losowaniu").
fn next_draw(store: &mp_core::DrawStore, to: u32) -> Option<mp_core::Draw> {
    store.draws.iter().find(|d| d.no > to).cloned()
}

fn dir_of(desc: bool) -> mp_core::analyze::common::SortDir {
    if desc {
        mp_core::analyze::common::SortDir::Desc
    } else {
        mp_core::analyze::common::SortDir::Asc
    }
}

fn set_crit(crit: usize) -> mp_core::analyze::combos::SetCriterion {
    match crit % 3 {
        0 => mp_core::analyze::combos::SetCriterion::Count,
        1 => mp_core::analyze::combos::SetCriterion::MaxSeries,
        _ => mp_core::analyze::combos::SetCriterion::CurrentGap,
    }
}

// --------------------------- prezentacja wyników ---------------------------

fn render_result(ui: &mut Ui, res: &R, a: &mut AnalysisUI) {
    ui.separator();
    match res {
        R::Text(t) => {
            scroll(ui, |ui| {
                ui.monospace(t);
            });
        }
        // Analiza 01: siatka liczb jak w oryginale — klik na numer -> szczegóły
        R::Numbers(rows, total) => {
            ui.label("Ilość wystąpień poszczególnych liczb:");
            egui::Grid::new("nums_grid").num_columns(10).spacing([4.0, 4.0]).show(ui, |ui| {
                for r in rows {
                    let picked = a.picked == Some(r.number);
                    let txt = format!("{:02}\n{}", r.number, r.stats.count);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(txt).color(if picked {
                                    egui::Color32::BLACK
                                } else {
                                    egui::Color32::from_rgb(255, 220, 90)
                                }),
                            )
                            .fill(if picked {
                                egui::Color32::from_rgb(255, 200, 0)
                            } else {
                                egui::Color32::from_rgb(45, 45, 45)
                            })
                            .min_size(egui::vec2(56.0, 40.0)),
                        )
                        .clicked()
                    {
                        a.picked = Some(r.number);
                    }
                    if r.number % 10 == 0 {
                        ui.end_row();
                    }
                }
            });
            ui.label("Kliknij w wybrany numer, aby uzyskać więcej informacji:");
            if let Some(n) = a.picked {
                if let Some(r) = rows.iter().find(|r| r.number == n) {
                    egui::Frame::none().fill(egui::Color32::from_rgb(25, 25, 25)).inner_margin(10.0).show(ui, |ui| {
                        ui.label(RichText::new(format!("Liczba: {:02}", r.number)).strong().color(egui::Color32::from_rgb(255, 200, 0)));
                        let avg_co = if r.stats.count > 0 { *total as f64 / r.stats.count as f64 } else { 0.0 };
                        ui.label(format!("Ilość wystąpień: {}", r.stats.count));
                        ui.label(format!("Średnio co: {:.2} losowań", avg_co));
                        ui.label(format!("Bieżąca przerwa: {} losowań", r.stats.current_gap));
                        ui.label(format!("Max przerwa: {} losowań", r.stats.max_gap));
                        ui.label(format!("Max seria: {} losowań", r.stats.max_series));
                    });
                }
            }
        }
        // Analizy 02/03: summary jak w oryginale + Rozkład / Rozkład 2
        R::Occur(st, events, hist) => {
            if a.view == 0 {
                let avg_co = if st.count > 0 {
                    let n_events = st.count;
                    let _ = n_events;
                    // średnio co: zakres / zdarzenia (przerwa = rozstęp; oryginał
                    // pokazuje "średnio co X losowań" wg zdarzeń)
                    let mut prev: Option<u32> = None;
                    let mut sum = 0u32;
                    for e in events {
                        if let Some(p) = prev {
                            sum += e.0 - p;
                        }
                        prev = Some(e.0);
                    }
                    if events.len() > 1 { sum as f64 / (events.len() - 1) as f64 } else { 0.0 }
                } else {
                    0.0
                };
                ui.label(RichText::new(format!(
                    "Zestaw: {}",
                    st.nums.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(", ")
                )).strong().color(egui::Color32::from_rgb(255, 200, 0)));
                ui.label(format!("Ilość wystąpień: {}", st.count));
                ui.label(format!("Średnio co: {:.2} losowań", avg_co));
                ui.label(format!("Bieżąca przerwa: {} losowań", st.current_gap));
                ui.label(format!("Max przerwa: {} losowań", st.max_gap));
                ui.label(format!("Max seria: {} losowań", st.max_series));
            } else if a.view == 1 {
                ui.label("Rozkład — kolejne wystąpienia (nr losowania, data, przerwa od poprzedniego):");
                scroll(ui, |ui| {
                    egui::Grid::new("ev").striped(true).show(ui, |ui| {
                        ui.strong("Lp");
                        ui.strong("Nr losowania");
                        ui.strong("Data");
                        ui.strong("Przerwa");
                        ui.end_row();
                        for (i, (no, date, gap)) in events.iter().enumerate() {
                            ui.monospace(format!("{}", i + 1));
                            ui.monospace(format!("{}", no));
                            ui.monospace(if date.is_empty() { "-" } else { date });
                            ui.monospace(format!("{}", gap));
                            ui.end_row();
                        }
                    });
                });
            } else {
                ui.label("Rozkład 2 — liczba losowań wg liczby trafień zestawu:");
                egui::Grid::new("h").striped(true).show(ui, |ui| {
                    ui.strong("Trafień");
                    ui.strong("Losowań");
                    ui.end_row();
                    for (h, c) in hist.iter().enumerate() {
                        ui.monospace(format!("{}", h));
                        ui.monospace(format!("{}", c));
                        ui.end_row();
                    }
                });
            }
        }
        R::NumbersGaps(rows, hist) => {
            ui.label(format!("Histogram przerw (przerwa → ilość): {}", hist.iter().map(|(g, c)| format!("{}×{}", g, c)).collect::<Vec<_>>().join(", ")));
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Liczba");
                    ui.strong("Wyst.");
                    ui.strong("AktPrzerwa");
                    ui.strong("MaxPrzerwa");
                    ui.end_row();
                    for r in rows {
                        ui.monospace(format!("{:02}", r.number));
                        ui.monospace(format!("{}", r.stats.count));
                        ui.monospace(format!("{}", r.stats.current_gap));
                        ui.monospace(format!("{}", r.stats.max_gap));
                        ui.end_row();
                    }
                });
            });
        }
        R::Similar(v, hist) => {
            ui.label(format!("Znaleziono {} podobnych losowań.", v.len()));
            if a.view == 2 {
                ui.label("Rozkład 2 — histogram pokrywających się liczb:");
                egui::Grid::new("h").striped(true).show(ui, |ui| {
                    ui.strong("Pokryło się liczb");
                    ui.strong("Losowań");
                    ui.end_row();
                    for (c, n) in hist.iter().enumerate() {
                        ui.monospace(format!("{}", c));
                        ui.monospace(format!("{}", n));
                        ui.end_row();
                    }
                });
            } else {
                scroll(ui, |ui| {
                    egui::Grid::new("t").striped(true).show(ui, |ui| {
                        // kolumny jak w oryginale
                        ui.strong("Lp.");
                        ui.strong("Numer losowania");
                        ui.strong("Data losowania");
                        ui.strong("Ilość pokrywających się liczb");
                        ui.end_row();
                        for (i, s) in v.iter().enumerate() {
                            ui.monospace(format!("{:04}", i + 1));
                            ui.monospace(format!("{}", s.no));
                            ui.monospace(if s.date.is_empty() { "-".to_string() } else { s.date.clone() });
                            ui.monospace(format!("{}", s.common.len()));
                            ui.end_row();
                        }
                    });
                });
            }
        }
        // Analiza 05: kolorowa mapa rozkładu
        R::Map(rows, sums, highlight, max_num) => {
            let color_on = a.desc;
            let cell = 20.0_f32;
            ui.label(format!("{} losowań (krok: co n-te losowanie)", rows.len()));
            scroll(ui, |ui| {
                egui::Grid::new("map").spacing([2.0, 2.0]).show(ui, |ui| {
                    ui.strong("Nr");
                    ui.strong("Data");
                    for n in 1..=*max_num {
                        let hl = (highlight >> (n - 1)) & 1 == 1;
                        ui.strong(
                            RichText::new(format!("{}", n)).color(if hl {
                                egui::Color32::from_rgb(255, 210, 0)
                            } else {
                                egui::Color32::WHITE
                            }),
                        );
                    }
                    ui.end_row();
                    for (no, date, mask) in rows {
                        ui.monospace(format!("{}", no));
                        ui.monospace(if date.is_empty() { "-".into() } else { date.clone() });
                        for n in 1..=*max_num {
                            let hit = (mask >> (n - 1)) & 1 == 1;
                            let hl = (highlight >> (n - 1)) & 1 == 1;
                            let (fill, fg) = if hit {
                                if hl {
                                    (egui::Color32::from_rgb(255, 200, 0), egui::Color32::BLACK)
                                } else {
                                    (egui::Color32::from_rgb(0, 130, 200), egui::Color32::WHITE)
                                }
                            } else if hl {
                                (egui::Color32::from_rgb(90, 80, 0), egui::Color32::from_rgb(255, 210, 0))
                            } else {
                                (egui::Color32::from_rgb(20, 20, 20), egui::Color32::from_gray(70))
                            };
                            if color_on {
                                let _ = ui.add(
                                    egui::Button::new(RichText::new(format!("{:02}", n)).color(fg).size(9.0))
                                        .fill(fill)
                                        .min_size(egui::vec2(cell, cell * 0.8)),
                                );
                            } else {
                                ui.monospace(RichText::new(if hit { "XX" } else { " ." }).size(9.0));
                            }
                        }
                        ui.end_row();
                    }
                    // suma kolumn
                    ui.strong("Suma");
                    ui.monospace("");
                    for n in 1..=*max_num {
                        ui.strong(RichText::new(format!("{}", sums[n as usize])).size(9.0));
                    }
                    ui.end_row();
                });
            });
        }
        R::RankNumbers(rows, hits, total, info) => {
            ui.horizontal(|ui| {
                match info {
                    Some((no, date)) => { ui.label(format!("Trafionych: {} z {} = {:.2}% (w losowaniu nr {} z dnia {})", hits, total, if *total > 0 { *hits as f64 / *total as f64 * 100.0 } else { 0.0 }, no, date)); }
                    None => { ui.label(format!("Trafionych: {} z {} = {:.2}% (brak następnego losowania po zakresie)", hits, total, if *total > 0 { *hits as f64 / *total as f64 * 100.0 } else { 0.0 })); }
                }
                if ui.button("Analiza 01").clicked() {
                    a.jump = Some(1);
                }
            });
            scroll(ui, |ui| {
                egui::Grid::new("t06").striped(true).show(ui, |ui| {
                    ui.strong("Pozycja");
                    ui.strong("Liczba");
                    ui.strong("Ilość");
                    ui.strong("Max przerwa");
                    ui.strong("Bieżąca");
                    ui.strong("Max seria");
                    ui.end_row();
                    for (i, r) in rows.iter().enumerate() {
                        ui.monospace(format!("{}", i + 1));
                        ui.monospace(format!("{:02}", r.number));
                        ui.monospace(format!("{}", r.stats.count));
                        ui.monospace(format!("{}", r.stats.max_gap));
                        ui.monospace(format!("{}", r.stats.current_gap));
                        ui.monospace(format!("{}", r.stats.max_series));
                        ui.end_row();
                    }
                });
            });
        }
        R::RankHits(rows, hist, info) => {
            let size = hist.len().saturating_sub(1);
            ui.horizontal(|ui| {
                match info {
                    Some((no, date)) => {
                        for k in 1..=size.min(3) {
                            ui.label(format!("Trafionych {}/{}: {} = {:.2}%", k, size, hist[k], if !rows.is_empty() { hist[k] as f64 / rows.len() as f64 * 100.0 } else { 0.0 }));
                        }
                        ui.label(format!("(losowanie nr {} z dnia {})", no, date));
                    }
                    None => { ui.label("Brak następnego losowania po zakresie — statystyki trafień niedostępne."); }
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Zapisz zestawy").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("zestawy.txt").save_file() {
                        let txt: String = rows.iter().map(|s| s.nums.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("\n");
                        if let Err(e) = std::fs::write(&path, txt) {
                            a.text = format!("Błąd zapisu: {}", e);
                        }
                    }
                }
                let target: u8 = if size >= 3 { 3 } else { 2 };
                if ui.button(format!("Analiza {:02}", target)).clicked() {
                    a.jump = Some(target);
                }
            });
            scroll(ui, |ui| {
                egui::Grid::new("t078").striped(true).show(ui, |ui| {
                    ui.strong("Pozycja");
                    if size >= 3 { ui.strong("Liczba 1"); ui.strong("Liczba 2"); ui.strong("Liczba 3"); }
                    else { ui.strong("Liczba 1"); ui.strong("Liczba 2"); }
                    ui.strong("Ilość");
                    ui.strong("Max przerwa");
                    ui.strong("Bieżąca");
                    ui.strong("Max seria");
                    ui.end_row();
                    for (i, r) in rows.iter().enumerate() {
                        ui.monospace(format!("{}", i + 1));
                        for n in &r.nums {
                            ui.monospace(format!("{:02}", n));
                        }
                        ui.monospace(format!("{}", r.count));
                        ui.monospace(format!("{}", r.max_gap));
                        ui.monospace(format!("{}", r.current_gap));
                        ui.monospace(format!("{}", r.max_series));
                        ui.end_row();
                    }
                });
            });
        }
        R::Ranking(rows) => {
            ui.label(format!("Pokazano {} zestawów.", rows.len()));
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Lp");
                    ui.strong("Zestaw");
                    ui.strong("Wystąpienia");
                    ui.strong("MaxSeria");
                    ui.strong("AktPrzerwa");
                    ui.end_row();
                    for (i, r) in rows.iter().enumerate() {
                        ui.monospace(format!("{}", i + 1));
                        ui.monospace(r.nums.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(","));
                        ui.monospace(format!("{}", r.count));
                        ui.monospace(format!("{}", r.max_series));
                        ui.monospace(format!("{}", r.current_gap));
                        ui.end_row();
                    }
                });
            });
        }
        R::Sys3(r) => {
            ui.label(format!("Histogram trafień (0–5): {:?}", r.hit_hist));
            ui.label(format!("Losowania z min. 1 piątką >= 3 trafień: {}", r.good_draws.len()));
            scroll(ui, |ui| {
                for s in &r.sets {
                    ui.monospace(format!(
                        "{} → wystąpienia: {}, max seria: {}",
                        s.nums.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(","),
                        s.count,
                        s.max_series
                    ));
                }
            });
        }
        R::Tens(r) => {
            ui.label(format!("Średnio trafień na losowanie: {:.2}", r.avg_hits));
            if let Some((no, h)) = r.best_draw {
                ui.label(format!("Najlepsze losowanie: nr {} ({} trafień)", no, h));
            }
            ui.label("Pewniaki (najdłuższa aktualna przerwa):");
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Liczba");
                    ui.strong("Przerwa");
                    ui.strong("Wystąpienia");
                    ui.end_row();
                    for (n, g, c) in r.pewniaki.iter().take(80) {
                        ui.monospace(format!("{:02}", n));
                        ui.monospace(format!("{}", g));
                        ui.monospace(format!("{}", c));
                        ui.end_row();
                    }
                });
            });
        }
        R::SetTest(r) => {
            ui.label(format!(
                "Zdarzeń ({}/{} trafień): {}, max przerwa między zdarzeniami: {}, aktualna przerwa: {}",
                r.from_hits, r.to_hits, r.events, r.max_gap, r.current_gap
            ));
            ui.label(format!("Histogram trafień: {:?}", r.hit_hist));
            scroll(ui, |ui| {
                for p in &r.positions {
                    ui.monospace(format!("pozycja: {}", p + 1));
                }
            });
        }
        R::Params(p, st) => {
            ui.label(format!(
                "Suma: min {}, max {}, śr. {:.1}, najczęstsza {}, parzystych śr. {:.2}, powtórzeń z poprz. śr. {:.2}",
                st.sum_min, st.sum_max, st.sum_avg, st.most_common_sum.0, st.even_avg, st.repeated_prev_avg
            ));
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Nr");
                    ui.strong("Data");
                    ui.strong("Suma");
                    ui.strong("Parz.");
                    ui.strong("Nisk.");
                    ui.strong("Wys.");
                    ui.strong("Rozst.");
                    ui.strong("Powt.");
                    ui.end_row();
                    for x in p {
                        ui.monospace(format!("{}", x.no));
                        ui.monospace(&x.date);
                        ui.monospace(format!("{}", x.sum));
                        ui.monospace(format!("{}", x.even));
                        ui.monospace(format!("{}", x.low));
                        ui.monospace(format!("{}", x.high));
                        ui.monospace(format!("{}", x.spread));
                        ui.monospace(format!("{}", x.repeated_prev));
                        ui.end_row();
                    }
                });
            });
        }
        R::Methods(v) => {
            for m in v {
                ui.label(format!(
                    "{}: śr. trafień {:.2}, max {}, rozkład {:?}",
                    m.method.label(),
                    m.avg_hits,
                    m.max_hits,
                    m.hit_hist
                ));
            }
        }
        R::TrendNum(gaps, hist, reps) => {
            ui.label(format!("Przerwy: {:?}", gaps));
            ui.label(format!("Histogram przerw: {:?}", hist));
            ui.label(format!("Powtórzone po sobie przerwy: {:?}", reps));
        }
        R::SetTrend(t) => {
            ui.label(format!("Śr. trafień: {:.2}, max seria trafień: {}", t.avg_hits, t.max_hit_series));
            ui.label("Najczęstsze wzorce:");
            scroll(ui, |ui| {
                for (p, c) in t.patterns.iter().take(50) {
                    ui.monospace(format!("{:?} × {}", p, c));
                }
            });
        }
        R::Pyramid(rows) => {
            scroll(ui, |ui| {
                for (i, r) in rows.iter().enumerate() {
                    ui.monospace(format!(
                        "poz. {}: [{}] → komplet w {} losowaniach (dotkniętych: {})",
                        i + 1,
                        r.nums.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(","),
                        r.count,
                        r.count_any
                    ));
                }
            });
        }
        R::After(v) => {
            if v.is_empty() {
                ui.label("Brak wystąpień liczby.");
            } else {
                ui.label(format!("Liczba padła {} razy; w następnym losowaniu najczęściej:", v[0].1));
                scroll(ui, |ui| {
                    egui::Grid::new("t").striped(true).show(ui, |ui| {
                        ui.strong("Liczba");
                        ui.strong("Ile razy po");
                        ui.end_row();
                        for (n, c) in v.iter().skip(1).take(80) {
                            ui.monospace(format!("{:02}", n));
                            ui.monospace(format!("{}", c));
                            ui.end_row();
                        }
                    });
                });
            }
        }
        R::Grouped(rows) => {
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Liczba");
                    ui.strong("Suma");
                    ui.strong("MaxBlok");
                    ui.strong("MaxSeriaBloków");
                    ui.strong("Nieobecne bloki (od końca)");
                    ui.end_row();
                    for r in rows {
                        ui.monospace(format!("{:02}", r.number));
                        ui.monospace(format!("{}", r.total));
                        ui.monospace(format!("{}", r.max_block));
                        ui.monospace(format!("{}", r.max_block_series));
                        ui.monospace(format!("{}", r.absent_streak_blocks));
                        ui.end_row();
                    }
                });
            });
        }
        R::System(sys, lines, (ok, bad, checked)) => {
            ui.label(format!(
                "System: n={}, k={}, gwarancja {} trafień przy {} trafnych — {} zakładów (pełny: {})",
                sys.n,
                sys.k,
                sys.guarantee_t,
                sys.guarantee_m,
                sys.lines.len(),
                mp_core::sysgen::choose(sys.n, sys.k)
            ));
            ui.label(format!(
                "Weryfikacja gwarancji: {} (sprawdzono {} celów, błędów: {})",
                if *ok { "OK" } else { "NIE" },
                checked,
                bad
            ));
            ui.label("Zakłady z podstawionymi liczbami:");
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Lp");
                    ui.strong("Zakład");
                    ui.end_row();
                    for (i, l) in lines.iter().enumerate() {
                        ui.monospace(format!("{}", i + 1));
                        ui.monospace(l.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(","));
                        ui.end_row();
                    }
                });
            });
        }
        R::Cost(r) => {
            ui.label(format!(
                "Wynik gry: wpłacono {:.2} zł, wygrano {:.2} zł, saldo {:.2} zł (ROI: {:.2}%)",
                r.total_stake, r.total_win, r.balance, r.roi
            ));
            if let Some((no, w)) = r.best_draw {
                ui.label(format!("Najlepsze losowanie: nr {} (+{:.2} zł)", no, w));
            }
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Nr");
                    ui.strong("Trafień");
                    ui.strong("Koszt");
                    ui.strong("Wygrana");
                    ui.strong("Saldo");
                    ui.end_row();
                    for row in &r.rows {
                        ui.monospace(format!("{}", row.0));
                        ui.monospace(format!("{}", row.1));
                        ui.monospace(format!("{:.2}", row.2));
                        ui.monospace(format!("{:.2}", row.3));
                        ui.monospace(format!("{:.2}", row.4));
                        ui.end_row();
                    }
                });
            });
        }
    }
}

/// Tekstowa reprezentacja wyniku — dla "Zapisz do pliku" (jak w oryginale).
fn format_result_text(res: &R) -> String {
    let mut o = String::new();
    match res {
        R::Text(t) => o.push_str(t),
        R::Numbers(rows, total) => {
            o.push_str("Liczba;Wystąpienia;ŚrednioCo;BieżącaPrzerwa;MaxPrzerwa;MaxSeria\n");
            for r in rows {
                let avg = if r.stats.count > 0 { *total as f64 / r.stats.count as f64 } else { 0.0 };
                o.push_str(&format!(
                    "{:02};{};{:.2};{};{};{}\n",
                    r.number, r.stats.count, avg, r.stats.current_gap, r.stats.max_gap, r.stats.max_series
                ));
            }
        }
        R::Occur(st, events, hist) => {
            o.push_str(&format!(
                "Zestaw: {};IlośćWystąpień;{};BieżącaPrzerwa;{};MaxPrzerwa;{};MaxSeria;{}\n",
                st.nums.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(","),
                st.count, st.current_gap, st.max_gap, st.max_series
            ));
            o.push_str("\nRozkład (Lp;NrLosowania;Data;Przerwa):\n");
            for (i, (no, date, gap)) in events.iter().enumerate() {
                o.push_str(&format!("{};{};{};{}\n", i + 1, no, date, gap));
            }
            o.push_str("\nRozkład 2 (Trafień;Losowań):\n");
            for (h, c) in hist.iter().enumerate() {
                o.push_str(&format!("{};{}\n", h, c));
            }
        }
        R::RankNumbers(rows, hits, total, info) => {
            match info {
                Some((no, date)) => o.push_str(&format!("Trafionych: {} z {} = {:.2}% (losowanie nr {} z {})\n", hits, total, if *total > 0 { *hits as f64 / *total as f64 * 100.0 } else { 0.0 }, no, date)),
                None => o.push_str(&format!("Trafionych: {} z {}\n", hits, total)),
            }
            o.push_str("Pozycja;Liczba;Ilość;MaxPrzerwa;Bieżąca;MaxSeria\n");
            for (i, r) in rows.iter().enumerate() {
                o.push_str(&format!("{};{:02};{};{};{};{}\n", i + 1, r.number, r.stats.count, r.stats.max_gap, r.stats.current_gap, r.stats.max_series));
            }
        }
        R::RankHits(rows, hist, info) => {
            let size = hist.len().saturating_sub(1);
            match info {
                Some((no, date)) => {
                    for k in 1..=size.min(3) {
                        o.push_str(&format!("Trafionych {}/{}: {} = {:.2}%\n", k, size, hist[k], if !rows.is_empty() { hist[k] as f64 / rows.len() as f64 * 100.0 } else { 0.0 }));
                    }
                    o.push_str(&format!("(losowanie nr {} z {})\n", no, date));
                }
                None => o.push_str("Brak następnego losowania po zakresie.\n"),
            }
            o.push_str("Pozycja;Zestaw;Ilość;MaxPrzerwa;Bieżąca;MaxSeria\n");
            for (i, r) in rows.iter().enumerate() {
                o.push_str(&format!("{};{};{};{};{};{}\n",
                    i + 1,
                    r.nums.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(","),
                    r.count, r.max_gap, r.current_gap, r.max_series));
            }
        }
        R::Ranking(rows) => {
            o.push_str("Lp;Zestaw;Wystąpienia;MaxSeria;AktPrzerwa\n");
            for (i, r) in rows.iter().enumerate() {
                o.push_str(&format!(
                    "{};{};{};{};{}\n",
                    i + 1,
                    r.nums.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(","),
                    r.count, r.max_series, r.current_gap
                ));
            }
        }
        R::Params(p, st) => {
            o.push_str(&format!(
                "Suma: min {} max {} śr {:.1} najczęstsza {};Nr;Data;Suma;Parzyste;Niskie;Wysokie;Rozstęp;Powtórzenia\n",
                st.sum_min, st.sum_max, st.sum_avg, st.most_common_sum.0
            ));
            for x in p {
                o.push_str(&format!(
                    "{};{};{};{};{};{};{};{}\n",
                    x.no, x.date, x.sum, x.even, x.low, x.high, x.spread, x.repeated_prev
                ));
            }
        }
        R::Cost(r) => {
            o.push_str(&format!(
                "Wpłacono {:.2};Wygrano {:.2};Saldo {:.2};ROI {:.2}%\n",
                r.total_stake, r.total_win, r.balance, r.roi
            ));
            o.push_str("Nr;Trafień;Koszt;Wygrana;Saldo\n");
            for row in &r.rows {
                o.push_str(&format!("{};{};{:.2};{:.2};{:.2}\n", row.0, row.1, row.2, row.3, row.4));
            }
        }
        R::System(sys, lines, _) => {
            o.push_str(&format!("System n={};k={};gwarancja {}/{};zakładów {}\n", sys.n, sys.k, sys.guarantee_t, sys.guarantee_m, sys.lines.len()));
            o.push_str("Lp;Zakład\n");
            for (i, l) in lines.iter().enumerate() {
                o.push_str(&format!("{};{}\n", i + 1, l.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")));
            }
        }
        R::NumbersGaps(rows, hist) => {
            o.push_str("Liczba;Wystąpienia;BieżącaPrzerwa;MaxPrzerwa\n");
            for r in rows {
                o.push_str(&format!("{:02};{};{};{}\n", r.number, r.stats.count, r.stats.current_gap, r.stats.max_gap));
            }
            o.push_str(&format!("\nHistogram: {:?}\n", hist));
        }
        R::Similar(v, hist) => {
            o.push_str("Lp;NumerLosowania;DataLosowania;IlośćPokrywających\n");
            for (i, s) in v.iter().enumerate() {
                o.push_str(&format!("{};{};{};{}\n", i + 1, s.no, s.date, s.common.len()));
            }
            o.push_str("\nRozkład 2 (pokryło się;losowań):\n");
            for (c, n) in hist.iter().enumerate() {
                o.push_str(&format!("{};{}\n", c, n));
            }
        }
        R::Map(rows, _sums, highlight, _max) => {
            o.push_str("Nr;Data;Liczby\n");
            for (no, date, mask) in rows {
                let nums = mp_core::model::nums_of(*mask);
                o.push_str(&format!("{};{};{}\n", no, date,
                    nums.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(",")));
            }
            let _ = highlight;
        }
        R::Sys3(r) => {
            o.push_str(&format!("Histogram trafień: {:?}\n", r.hit_hist));
            for s in &r.sets {
                o.push_str(&format!("{};wystąpienia;{};maxseria;{}\n",
                    s.nums.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(","), s.count, s.max_series));
            }
        }
        R::Tens(r) => {
            o.push_str("Średnio trafień;{:.2}\n");
            o.push_str("Liczba;Przerwa;Wystąpienia\n");
            for (n, g, c) in &r.pewniaki {
                o.push_str(&format!("{};{};{}\n", n, g, c));
            }
        }
        R::SetTest(r) => {
            o.push_str(&format!("Zdarzeń {}/{}: {};maxPrzerwa {};aktPrzerwa {}\nhistogram {:?}\npozycje:\n",
                r.from_hits, r.to_hits, r.events, r.max_gap, r.current_gap, r.hit_hist));
            for p in &r.positions {
                o.push_str(&format!("{}\n", p + 1));
            }
        }
        R::Methods(v) => {
            for m in v {
                o.push_str(&format!("{};śr;{:.2};max;{};rozkład;{:?}\n", m.method.label(), m.avg_hits, m.max_hits, m.hit_hist));
            }
        }
        R::TrendNum(gaps, hist, reps) => {
            o.push_str(&format!("Przerwy: {:?}\nHistogram: {:?}\nPowtórzone: {:?}\n", gaps, hist, reps));
        }
        R::SetTrend(t) => {
            o.push_str(&format!("Śr. trafień: {:.2}; max seria: {}\nWzorce:\n", t.avg_hits, t.max_hit_series));
            for (p, c) in t.patterns.iter().take(500) {
                o.push_str(&format!("{:?};{}\n", p, c));
            }
        }
        R::Pyramid(rows) => {
            for (i, r) in rows.iter().enumerate() {
                o.push_str(&format!("poz. {};{};{};{}\n", i + 1,
                    r.nums.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(","), r.count, r.count_any));
            }
        }
        R::After(v) => {
            o.push_str("Liczba;IleRazyPo\n");
            for (n, c) in v.iter().skip(1) {
                o.push_str(&format!("{};{}\n", n, c));
            }
        }
        R::Grouped(rows) => {
            o.push_str("Liczba;Suma;MaxBlok;MaxSeriaBloków;Nieobecne\n");
            for r in rows {
                o.push_str(&format!("{};{};{};{};{}\n", r.number, r.total, r.max_block, r.max_block_series, r.absent_streak_blocks));
            }
        }
    }
    o
}
