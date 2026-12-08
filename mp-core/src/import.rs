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

/// Aktualizacja wyników z internetu (lotto.pl API).
/// Zwraca liczbę nowych losowań lub opis błędu (program offline-tolerancyjny).
pub fn update_from_web(store: &mut DrawStore, game: GameKind) -> Result<usize, String> {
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
    let resp = ureq::get(url).timeout(std::time::Duration::from_secs(30)).call().map_err(|e| e.to_string())?;
    let body: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
    let added = ingest_web_payload(store, &body);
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
