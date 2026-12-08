//! Ekrany analiz 01–25. Każda analiza: parametry (zakres losowań, liczby,
//! kryteria) + obliczenie w tle na wszystkich rdzeniach + tabela wyników.

use super::{parse_nums, range_bar, scroll, AnalysisUI, R};
use crate::state::AppState;
use eframe::egui::{self, RichText, Ui};

pub fn show(ui: &mut Ui, n: u8, state: &mut AppState, a: &mut AnalysisUI) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Analiza {:02}", n)).heading());
        ui.separator();
        ui.label(title(n));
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
        9 => a09(ui, a, &mut compute),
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

    if let Some(res) = a.take_result() {
        render_result(ui, res);
    } else if a.has_job() {
        ui.add_space(10.0);
        ui.spinner();
        ui.label("Obliczanie (wszystkie rdzenie CPU)...");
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
    ui.label("Statystyka każdej liczby: wystąpienia, przerwy, serie, ostatnie wystąpienie.");
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a02_03(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool, n: u8) {
    ui.label(if n == 2 {
        "Podaj parę liczb (dwie liczby po przecinku). Program wskaże losowania, w których obie wystąpiły, oraz przerwy i serie."
    } else {
        "Podaj trójkę liczb (trzy liczby po przecinku)."
    });
    nums_field(ui, a, "Liczby:");
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a04(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Losowania mające wspólne liczby z wybranym losowaniem bazowym.");
    ui.horizontal(|ui| {
        ui.label("Losowanie bazowe (nr):");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("Min. wspólnych liczb:");
        ui.text_edit_singleline(&mut a.e2);
    });
    if range_bar(ui, a, "Szukaj") {
        *compute = true;
    }
}

fn a05(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Mapa rozkładu: losowania × liczby, z sumami kolumn.");
    ui.horizontal(|ui| {
        ui.label("Pokaż ostatnie N losowań:");
        ui.text_edit_singleline(&mut a.e3);
    });
    if range_bar(ui, a, "Rysuj mapę") {
        *compute = true;
    }
}

fn a06(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Ranking liczb wg kryterium + TESTER własnego zestawu.");
    ui.horizontal(|ui| {
        ui.label("Kryterium:");
        crit_combo(ui, a, &["wystąpienia", "max przerwa", "śr. przerwa", "aktualna przerwa", "max seria", "ostatnie wystąpienie"]);
        ui.checkbox(&mut a.desc, "malejąco");
    });
    nums_field(ui, a, "TESTER — zestaw liczb (opcjonalnie):");
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a07_08(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool, n: u8) {
    ui.label(format!("Ranking {} wg liczby wspólnych wystąpień (kryteria: wystąpienia, seria, przerwa).", if n == 7 { "par" } else { "trójek" }));
    ui.horizontal(|ui| {
        ui.label("Kryterium:");
        crit_combo(ui, a, &["wystąpienia", "max seria", "aktualna przerwa"]);
        ui.checkbox(&mut a.desc, "malejąco");
        ui.label("Min. wystąpień:");
        ui.text_edit_singleline(&mut a.e1);
        ui.label("Limit wyników:");
        ui.text_edit_singleline(&mut a.e3);
    });
    ui.label("Analiza na wszystkich liczbach (puste) lub własnym zbiorze:");
    ui.text_edit_singleline(&mut a.nums);
    if range_bar(ui, a, "Oblicz") {
        *compute = true;
    }
}

fn a09(ui: &mut Ui, a: &mut AnalysisUI, compute: &mut bool) {
    ui.label("Skuteczność 16 piątek (system 3-skreśleniowy) — po jednej piątce na linii:");
    ui.add(egui::TextEdit::multiline(&mut a.text).desired_rows(5).desired_width(600.0));
    if range_bar(ui, a, "Testuj") {
        *compute = true;
    }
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

    let job = move || -> R {
        let draws: Vec<mp_core::Draw> = store.range(from, to).to_vec();
        if draws.is_empty() {
            return R::Text(format!("Brak losowań w zakresie {}–{} — wczytaj bazę w module Losowania.", from, to));
        }
        match n {
            1 => R::Numbers(mp_core::analyze::singles::analyze_numbers(&draws, max_num, num_crit(crit), dir_of(desc))),
            2 | 3 => {
                if nums.len() < 2 {
                    R::Text("Podaj co najmniej 2 liczby.".into())
                } else {
                    let (pos, st) = mp_core::analyze::combos::occurrences(&draws, &nums);
                    R::Occur(st, pos)
                }
            }
            4 => {
                let base: u32 = e1.trim().parse().unwrap_or(0);
                let min_hits: u32 = e2.trim().parse().unwrap_or(2);
                R::Similar(mp_core::analyze::draws::similar_draws(&draws, base, min_hits))
            }
            5 => {
                let n_draws: usize = e3.trim().parse().unwrap_or(100);
                let start = draws.len().saturating_sub(n_draws);
                let sums = mp_core::analyze::draws::map_column_sums(&draws[start..], max_num);
                R::Text(render_map_text(&draws[start..], &sums, max_num))
            }
            6 => R::Numbers(mp_core::analyze::singles::analyze_numbers(&draws, max_num, num_crit(crit), dir_of(desc))),
            7 | 8 => {
                let size = if n == 7 { 2 } else { 3 };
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
            9 => {
                let sets = mp_core::analyze::sets::parse_sets(&text);
                if sets.is_empty() {
                    R::Text("Podaj zestawy piątek (jeden na linię).".into())
                } else {
                    R::Sys3(mp_core::analyze::sets::system3(&draws, &sets))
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

fn num_crit(crit: usize) -> mp_core::analyze::singles::NumberCriterion {
    match crit % 6 {
        0 => mp_core::analyze::singles::NumberCriterion::Occurrences,
        1 => mp_core::analyze::singles::NumberCriterion::MaxGap,
        2 => mp_core::analyze::singles::NumberCriterion::AvgGap,
        3 => mp_core::analyze::singles::NumberCriterion::CurrentGap,
        4 => mp_core::analyze::singles::NumberCriterion::MaxSeries,
        _ => mp_core::analyze::singles::NumberCriterion::LastSeen,
    }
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

fn render_map_text(draws: &[mp_core::Draw], sums: &[u32], max_num: u8) -> String {
    let mut s = String::new();
    s.push_str(&format!("Lp    |"));
    for n in 1..=max_num {
        s.push_str(&format!("{:2} ", n % 100));
    }
    s.push_str("| data\n");
    s.push_str(&"-".repeat(10 + 3 * max_num as usize + 8));
    s.push('\n');
    for d in draws {
        s.push_str(&format!("{:<6}|", d.no));
        for n in 1..=max_num {
            if d.contains(n) {
                s.push_str(" XX");
            } else {
                s.push_str("  .");
            }
        }
        s.push_str(&format!("| {}\n", d.date));
    }
    s.push_str(&format!("{:<6}|", "suma"));
    for n in 1..=max_num {
        s.push_str(&format!("{:3}", sums[n as usize]));
    }
    s.push_str("|\n");
    s
}

// --------------------------- prezentacja wyników ---------------------------

fn render_result(ui: &mut Ui, res: R) {
    ui.separator();
    match res {
        R::Text(t) => {
            scroll(ui, |ui| {
                ui.monospace(t);
            });
        }
        R::Numbers(rows) => {
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Liczba");
                    ui.strong("Wyst.");
                    ui.strong("MaxPrzerwa");
                    ui.strong("ŚrPrzerwa");
                    ui.strong("AktPrzerwa");
                    ui.strong("MaxSeria");
                    ui.strong("Ostatnio");
                    ui.end_row();
                    for r in &rows {
                        ui.monospace(format!("{:02}", r.number));
                        ui.monospace(format!("{}", r.stats.count));
                        ui.monospace(format!("{}", r.stats.max_gap));
                        ui.monospace(format!("{:.1}", r.stats.avg_gap));
                        ui.monospace(format!("{}", r.stats.current_gap));
                        ui.monospace(format!("{}", r.stats.max_series));
                        ui.monospace(format!("{}", r.stats.last_pos.map(|p| p + 1).unwrap_or(0)));
                        ui.end_row();
                    }
                });
            });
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
                    for r in &rows {
                        ui.monospace(format!("{:02}", r.number));
                        ui.monospace(format!("{}", r.stats.count));
                        ui.monospace(format!("{}", r.stats.current_gap));
                        ui.monospace(format!("{}", r.stats.max_gap));
                        ui.end_row();
                    }
                });
            });
        }
        R::Occur(st, pos) => {
            ui.label(format!(
                "Zestaw {}: wystąpienia: {}, max przerwa: {}, aktualna przerwa: {}, max seria: {}",
                st.nums.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(", "),
                st.count,
                st.max_gap,
                st.current_gap,
                st.max_series
            ));
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Lp");
                    ui.strong("Pozycja w zakresie");
                    ui.end_row();
                    for (i, p) in pos.iter().enumerate() {
                        ui.monospace(format!("{}", i + 1));
                        ui.monospace(format!("{}", p + 1));
                        ui.end_row();
                    }
                });
            });
        }
        R::Similar(v) => {
            ui.label(format!("Znaleziono {} podobnych losowań.", v.len()));
            scroll(ui, |ui| {
                egui::Grid::new("t").striped(true).show(ui, |ui| {
                    ui.strong("Nr");
                    ui.strong("Data");
                    ui.strong("Wspólnych");
                    ui.strong("Wspólne liczby");
                    ui.end_row();
                    for s in &v {
                        ui.monospace(format!("{}", s.no));
                        ui.monospace(&s.date);
                        ui.monospace(format!("{}", s.common.len()));
                        ui.monospace(s.common.iter().map(|n| format!("{:02}", n)).collect::<Vec<_>>().join(", "));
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
                    for x in &p {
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
            for m in &v {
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
                    for r in &rows {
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
                if ok { "OK" } else { "NIE" },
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
