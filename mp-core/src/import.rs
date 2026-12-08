//! Losowania: import/eksport, zapis bazy (JSON), aktualizacja z internetu.

use crate::model::{Draw, DrawStore, GameKind};
use std::io::Read;

/// Parsuje losowania z tekstu. Obsługiwane formaty (linia = losowanie):
///  - "nr;data;1,2,3,..."
///  - "nr 1 2 3 ..." lub "1,2,3,..." (bez numeru — nadawany kolejno)
///  - "data;1,2,3" (data DD.MM.YYYY lub YYYY-MM-DD)
/// Zwraca listę losowań lub opis błędu z numerem linii.
pub fn parse_draws_text(text: &str, start_no: u32) -> Result<Vec<Draw>, String> {
    let mut out = Vec::new();
    let mut auto = start_no;
    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let parsed = parse_line(line).map_err(|e| format!("linia {}: {}", line_no + 1, e))?;
        let no = match parsed.0 {
            Some(n) => n,
            None => {
                auto += 1;
                auto
            }
        };
        out.push(Draw::new(no, parsed.1, parsed.2, parsed.3));
    }
    Ok(out)
}

type Parsed = (Option<u32>, String, Vec<u8>, Option<u8>);

fn parse_line(line: &str) -> Result<Parsed, String> {
    let mut no = None;
    let mut date = String::new();
    let mut plus = None;

    let parts: Vec<&str> = line
        .split(|c: char| c == ';' || c == '|' || c == '\t')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    if parts.len() >= 2 {
        let mut idx = 0;
        if parts[0].chars().all(|c| c.is_ascii_digit()) && parts[0].len() <= 8 && looks_like_no(parts[0]) {
            no = parts[0].parse().ok();
            idx = 1;
        }
        if parts.len() > idx {
            let maybe_date = parts[idx];
            if maybe_date.len() >= 8 && maybe_date.contains(['.', '-']) {
                date = normalize_date(maybe_date);
                idx += 1;
            }
        }
        let joined = parts[idx..].join(" ");
        let nums_str: Vec<&str> = joined.split(|c: char| c == ',' || c.is_whitespace()).collect();
        let mut nums = Vec::new();
        let mut it = nums_str.iter().peekable();
        while let Some(t) = it.next() {
            let t = t.trim();
            if t.is_empty() {
                continue;
            }
            if t == "+" {
                if let Some(v) = it.peek().and_then(|n| n.trim().parse::<u8>().ok()) {
                    plus = Some(v);
                }
                break;
            }
            let n: u8 = t.parse().map_err(|_| format!("nieprawidłowa liczba: \"{}\"", t))?;
            if (1..=90).contains(&n) {
                nums.push(n);
            } else {
                return Err(format!("liczba poza zakresem: {}", n));
            }
        }
        nums.sort();
        return Ok((no, date, nums, plus));
    }
    let tokens: Vec<&str> = line.split(|c: char| c == ',' || c.is_whitespace()).collect();
    let nums = extract_numbers(&tokens)?;
    Ok((no, date, nums, plus))
}

fn looks_like_no(s: &str) -> bool {
    !(s.len() > 1 && s.starts_with('0'))
}

fn extract_numbers(tokens: &[&str]) -> Result<Vec<u8>, String> {
    let mut v = Vec::new();
    for t in tokens {
        let t = t.trim();
        if t.is_empty() || t == "+" {
            continue;
        }
        let n: u8 = t.parse().map_err(|_| format!("nieprawidłowa liczba: \"{}\"", t))?;
        if (1..=90).contains(&n) {
            v.push(n);
        } else {
            return Err(format!("liczba poza zakresem: {}", n));
        }
    }
    v.sort();
    Ok(v)
}

fn normalize_date(s: &str) -> String {
    if s.contains('.') {
        let p: Vec<&str> = s.split('.').collect();
        if p.len() == 3 {
            return format!("{}-{}-{}", p[2], p[1], p[0]);
        }
    }
    s.to_string()
}

/// Zapis bazy do pliku JSON.
pub fn save_store(store: &DrawStore, path: &std::path::Path) -> Result<(), String> {
    let json = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

/// Odczyt bazy z pliku JSON.
pub fn load_store(path: &std::path::Path) -> Result<DrawStore, String> {
    let mut s = String::new();
    std::fs::File::open(path)
        .and_then(|mut f| f.read_to_string(&mut s))
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";

/// Aktualizacja wyników z internetu.
/// Najpierw lotto.pl (API), w razie odmowy — serwis multipasko.pl
/// (otwarta tabela ostatnich losowań, to samo źródło co oryginalny program).
/// Zwraca liczbę nowych losowań lub opis błędu (program offline-tolerancyjny).
pub fn update_from_web(store: &mut DrawStore, game: GameKind) -> Result<usize, String> {
    match update_lotto_pl(store, game) {
        Ok(n) => Ok(n),
        Err(e) => {
            let fallback = update_multipasko(store, game);
            match fallback {
                Ok(0) => Err(format!("lotto.pl: {}; multipasko: brak nowych losowań", e)),
                Ok(n) => Ok(n),
                Err(e2) => Err(format!("lotto.pl: {}; multipasko: {}", e, e2)),
            }
        }
    }
}

fn update_lotto_pl(store: &mut DrawStore, game: GameKind) -> Result<usize, String> {
    let url = match game {
        GameKind::MultiMulti => "https://www.lotto.pl/api/lotto/dates/20/results",
        GameKind::MultiMultiPlus => "https://www.lotto.pl/api/multi-multi-plus/results",
        GameKind::MiniLotto => "https://www.lotto.pl/api/mini-lotto/results",
        GameKind::Lotto => "https://www.lotto.pl/api/lotto/results",
        GameKind::LottoPlus => "https://www.lotto.pl/api/lotto-plus/results",
        GameKind::Kaskada => "https://www.lotto.pl/api/kaskada/results",
        GameKind::EkstraPensja => "https://www.lotto.pl/api/ekstra-pensja/results",
        GameKind::EkstraPremia => "https://www.lotto.pl/api/ekstra-premia/results",
        GameKind::Keno => "https://www.lotto.pl/api/keno/last-results",
        GameKind::Szybkie600 => "https://www.lotto.pl/api/szybkie-600/last-results",
        _ => return Err("gra nieobsługiwana przez aktualizację".into()),
    };
    let resp = ureq::get(&url)
        .set("User-Agent", UA)
        .set("Accept", "application/json, text/plain, */*")
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| e.to_string())?;
    let body: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
    let added = ingest_web_payload(store, &body);
    Ok(added)
}

/// Źródło zapasowe: serwis multipasko.pl — tabela ostatnich losowań.
/// Wiersz zawiera: nazwę gry, numer losowania, datę (DD.MM.RRRR),
/// godzinę i dokładnie `draw_size` liczb. Parsowanie tekstu po usunięciu
/// tagów HTML; wymagane dokładnie draw_size poprawnych liczb.
fn update_multipasko(store: &mut DrawStore, game: GameKind) -> Result<usize, String> {
    let url = match game {
        GameKind::Keno => "https://www.multipasko.pl/wyniki-lotto/keno/",
        GameKind::Szybkie600 => "https://www.multipasko.pl/wyniki-lotto/keno/",
        GameKind::MultiMulti | GameKind::MultiMultiPlus => "https://www.multipasko.pl/wyniki-lotto/multi-multi/",
        GameKind::MiniLotto => "https://www.multipasko.pl/wyniki-lotto/mini-lotto/",
        GameKind::Lotto => "https://www.multipasko.pl/wyniki-lotto/lotto/",
        GameKind::LottoPlus => "https://www.multipasko.pl/wyniki-lotto/lotto-plus/",
        GameKind::Kaskada => "https://www.multipasko.pl/wyniki-lotto/kaskada/",
        GameKind::EkstraPensja => "https://www.multipasko.pl/wyniki-lotto/ekstra-pensja/",
        GameKind::EkstraPremia => "https://www.multipasko.pl/wyniki-lotto/ekstra-premia/",
        GameKind::Eurojackpot => "https://www.multipasko.pl/wyniki-lotto/eurojackpot/",
        _ => return Err("gra nieobsługiwana".into()),
    };
    let resp = ureq::get(url)
        .set("User-Agent", UA)
        .set("Accept", "text/html,*/*")
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| e.to_string())?;
    let html = resp.into_string().map_err(|e| e.to_string())?;
    update_multipasko_html(store, game, &html)
}

fn update_multipasko_html(store: &mut DrawStore, game: GameKind, html: &str) -> Result<usize, String> {
    let cfg = game.config();
    let mut html = html.replace("&nbsp;", " ").replace("\u{00a0}", " ").replace("\u{202f}", " ");

    // tekst bez tagów HTML (znaczniki zamieniane na spacje, by komórki
    // tabeli nie sklejały się ze sobą)
    let text: String = {
        let mut out = String::with_capacity(html.len());
        let mut in_tag = false;
        for ch in html.chars() {
            match ch {
                '<' => {
                    in_tag = true;
                    out.push(' ');
                }
                '>' => {
                    in_tag = false;
                    out.push(' ');
                }
                _ if !in_tag => out.push(ch),
                _ => {}
            }
        }
        out
    };
    let toks: Vec<String> = text
        .split(|c: char| c.is_whitespace() || c == '|' || c == '*')
        .filter(|t| !t.is_empty())
        .map(|t| t.trim().to_string())
        .collect();

    let game_word = match game {
        GameKind::Szybkie600 => "Szybkie",
        other => other.label().split(' ').next().unwrap_or(""),
    };
    let is_date = |t: &str| -> bool {
        let p: Vec<&str> = t.split('.').collect();
        p.len() == 3
            && p[0].len() == 2
            && p[1].len() == 2
            && p[2].len() == 4
            && p.iter().all(|x| x.chars().all(|c| c.is_ascii_digit()))
    };
    let is_digits = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());

    let mut added = 0usize;
    let mut i = 0usize;
    while i < toks.len() {
        // nazwa gry (Keno / Lotto / Kaskada ...) — dla "Szybkie 600" wystarczy "Szybkie"
        if toks[i].starts_with(game_word) && !game_word.is_empty() {
            // numer losowania: kolejne tokeny cyfrowe (z separatorami tysięcy),
            // aż do daty
            let mut digits = String::new();
            let mut j = i + 1;
            let mut date = String::new();
            let mut date_idx = 0usize;
            while j < toks.len() && j < i + 8 {
                if is_date(&toks[j]) {
                    date = toks[j].clone();
                    date_idx = j;
                    break;
                } else if is_digits(&toks[j]) && toks[j].len() <= 7 {
                    digits.push_str(&toks[j]);
                    j += 1;
                } else {
                    digits.clear();
                    break;
                }
            }
            if !date.is_empty() && !digits.is_empty() {
                if let Ok(no) = digits.parse::<u32>() {
                    // liczby losowania: po dacie, pomijamy godzinę (HH:MM)
                    let mut nums: Vec<u8> = Vec::new();
                    let mut k = date_idx + 1;
                    while k < toks.len() && nums.len() < cfg.draw_size as usize {
                        let t = &toks[k];
                        if t.contains(':') {
                            k += 1;
                            continue;
                        }
                        if let Ok(n) = t.parse::<u8>() {
                            if (1..=cfg.max_num).contains(&n) {
                                nums.push(n);
                            } else {
                                nums.clear();
                                break;
                            }
                        } else {
                            break; // pierwszy nienumeryczny token kończy zestaw
                        }
                        k += 1;
                    }
                    if nums.len() == cfg.draw_size as usize {
                        let len_before = store.len();
                        store.upsert(Draw::new(no, normalize_date(&date), nums, None));
                        if store.len() > len_before {
                            added += 1;
                        }
                        i = k;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    if added == 0 {
        return Err("nie znaleziono nowych losowań na stronie".into());
    }
    Ok(added)
}

/// Wspólne trawienie odpowiedzi API lotto.pl. Obsługuje listę wyników
/// (results) oraz pojedyncze losowanie.
pub fn ingest_web_payload(store: &mut DrawStore, v: &serde_json::Value) -> usize {
    let mut added = 0;
    if let Some(arr) = v.as_array() {
        for item in arr {
            added += ingest_web_payload(store, item);
        }
        return added;
    }
    if let Some(results) = v.get("results").and_then(|r| r.as_array()) {
        for item in results {
            added += ingest_web_payload(store, item);
        }
        return added;
    }
    if let Some(item) = v.as_object() {
        if let Some(draw) = parse_web_draw(item) {
            let len_before = store.len();
            store.upsert(draw);
            if store.len() > len_before {
                added += 1;
            }
        }
    }
    added
}

fn parse_web_draw(o: &serde_json::Map<String, serde_json::Value>) -> Option<Draw> {
    let no = o
        .get("drawNumber")
        .or_else(|| o.get("draw_number"))
        .and_then(|x| x.as_u64())
        .map(|x| x as u32);
    let date = o
        .get("drawDate")
        .or_else(|| o.get("draw_date"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let nums: Vec<u8> = o
        .get("resultsJson")
        .or_else(|| o.get("results"))
        .and_then(|x| x.as_str())
        .map(|s| {
            s.split(|c: char| c == ',' || c == '"' || c.is_whitespace())
                .filter_map(|t| t.trim().parse::<u8>().ok())
                .collect()
        })
        .unwrap_or_default();
    let nums = if nums.is_empty() {
        o.get("results")
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as u8)).collect())
            .unwrap_or_default()
    } else {
        nums
    };
    let plus = o.get("plus").and_then(|x| x.as_u64()).map(|x| x as u8);
    if no.is_none() || nums.is_empty() {
        return None;
    }
    Some(Draw::new(no.unwrap(), date, nums, plus))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_text_variants() {
        let t = "1;01.02.2020;1,2,3,4,5\n2;2020-02-04;6,7,8,9,10\n3,4,5,6,7\n";
        let ds = parse_draws_text(t, 0).unwrap();
        assert_eq!(ds.len(), 3);
        assert_eq!(ds[0].no, 1);
        assert_eq!(ds[0].date, "2020-02-01");
        assert_eq!(ds[0].numbers, vec![1, 2, 3, 4, 5]);
        assert_eq!(ds[2].no, 1); // auto nr start 0 + 1
        assert_eq!(ds[2].numbers, vec![3, 4, 5, 6, 7]);
    }

    #[test]
    fn parse_plus() {
        let t = "10;1.1.2020;5,10,15,+ 20\n";
        let ds = parse_draws_text(t, 0).unwrap();
        assert_eq!(ds[0].plus, Some(20));
        assert_eq!(ds[0].numbers, vec![5, 10, 15]);
    }

    #[test]
    fn roundtrip_json() {
        let mut st = DrawStore::new(GameKind::Keno);
        st.upsert(Draw::new(7, "2020-01-07".into(), vec![1, 2, 3], None));
        let dir = std::env::temp_dir().join("mp_test_store.json");
        save_store(&st, &dir).unwrap();
        let st2 = load_store(&dir).unwrap();
        assert_eq!(st2.draws[0].no, 7);
        assert_eq!(st2.draws[0].numbers, vec![1, 2, 3]);
        std::fs::remove_file(&dir).ok();
    }


    #[test]
    fn multipasko_parser_keno() {
        // fragment strony multipasko ( tabela ostatnich losowań Keno )
        let html = r#"<tr><td>Keno&nbsp;&nbsp;1&nbsp;529&nbsp;812</td><td>08.12.2026 &#9200;22:14</td><td><ul><li>02</li><li>03</li><li>05</li><li>13</li><li>16</li><li>18</li><li>28</li><li>33</li><li>41</li><li>48</li><li>53</li><li>54</li><li>56</li><li>57</li><li>59</li><li>62</li><li>64</li><li>67</li><li>68</li><li>70</li></ul></td><td>Mno\u017cnik: x2</td></tr>
<tr><td>Szybkie 600&nbsp;&nbsp;650&nbsp;989</td><td>08.12.2026 22:16</td><td><ul><li>07</li><li>10</li><li>17</li><li>19</li><li>29</li><li>30</li></ul></td></tr>
<tr><td>Keno&nbsp;&nbsp;1&nbsp;529&nbsp;811</td><td>08.12.2026 22:10</td><td><ul><li>01</li><li>09</li><li>14</li><li>18</li><li>19</li><li>21</li><li>25</li><li>27</li><li>34</li><li>35</li><li>36</li><li>40</li><li>50</li><li>58</li><li>59</li><li>60</li><li>63</li><li>65</li><li>68</li><li>69</li></ul></td></tr>"#;
        let mut st = DrawStore::new(GameKind::Keno);
        let n = update_multipasko_html(&mut st, GameKind::Keno, html).unwrap();
        assert_eq!(n, 2);
        assert_eq!(st.draws[0].no, 1529811);
        assert_eq!(st.draws[1].no, 1529812);
        assert_eq!(st.draws[1].numbers.len(), 20);
        assert!(st.draws[1].contains(2) && st.draws[1].contains(70));
        assert_eq!(st.draws[1].date, "2026-12-08");
    }

    #[test]
    fn web_payload() {
        let mut st = DrawStore::new(GameKind::Lotto);
        let v: serde_json::Value = serde_json::from_str(
            r#"{"drawNumber": 123, "drawDate": "2024-01-01", "resultsJson": "1, 2, 3, 4, 5, 6"}"#,
        )
        .unwrap();
        let n = ingest_web_payload(&mut st, &v);
        assert_eq!(n, 1);
        assert_eq!(st.draws[0].numbers.len(), 6);
    }
}
