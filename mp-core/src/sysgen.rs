//! Analiza 24: tworzenie systemów — pełne i skrócone (gwarancja t trafień
//! przy m trafnych z n skreślonych), z podstawianiem własnych liczb
//! pod gotowe szablony pozycji.

use rayon::prelude::*;

/// System: lista zakładów (zakresy indeksów 0-based na liście liczb).
#[derive(Debug, Clone)]
pub struct System {
    pub n: usize,
    pub k: usize,
    /// gwarancja: t trafień w co najmniej jednym zakładzie, gdy m liczb z n padnie
    pub guarantee_t: usize,
    pub guarantee_m: usize,
    pub lines: Vec<Vec<usize>>,
}

/// Wszystkie k-kombinacje indeksów 0..n (leksykograficznie, standardowy
/// algorytm następnika kombinacji).
pub fn all_combos(n: usize, k: usize) -> Vec<Vec<usize>> {
    if k == 0 || k > n {
        return Vec::new();
    }
    let count = choose(n, k);
    let mut out = Vec::with_capacity(count);
    let mut idx: Vec<usize> = (0..k).collect();
    loop {
        out.push(idx.clone());
        // następna kombinacja w porządku leksykograficznym
        let mut i = k; // najdalsza pozycja, którą da się podbić
        loop {
            if i == 0 {
                return out;
            }
            i -= 1;
            if idx[i] < n - k + i {
                break;
            }
        }
        idx[i] += 1;
        for j in i + 1..k {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

pub fn choose(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut r = 1usize;
    for i in 0..k {
        r = r * (n - i) / (i + 1);
    }
    r
}

/// Pełny system: wszystkie k-elementowe kombinacje z n liczb.
pub fn full_system(n: usize, k: usize) -> System {
    System { n, k, guarantee_t: k, guarantee_m: k, lines: all_combos(n, k) }
}

/// System skrócony (gwarancja t przy m): zachłanne pokrywanie.
/// Dla każdego m-elementowego podzbioru trafionych liczb co najmniej jeden
/// zakład musi zawierać >= t z nich.
pub fn abbreviated_system(n: usize, k: usize, t: usize, m: usize) -> System {
    assert!(k <= n, "k nie może przekraczać n");
    let t = t.min(k).max(1);
    let m = m.min(n).max(t);
    let candidates = all_combos(n, k);
    if candidates.is_empty() {
        return System { n, k, guarantee_t: t, guarantee_m: m, lines: Vec::new() };
    }
    let to_bits = |c: &[usize]| -> u128 { c.iter().fold(0u128, |acc, &i| acc | (1 << i)) };
    let cand_bits: Vec<u128> = candidates.iter().map(|c| to_bits(c)).collect();
    let targets: Vec<u128> = all_combos(n, m).iter().map(|c| to_bits(c)).collect();

    let mut chosen: Vec<Vec<usize>> = Vec::new();
    let mut uncovered: Vec<u128> = targets;

    while !uncovered.is_empty() {
        let best = cand_bits
            .par_iter()
            .enumerate()
            .map(|(ci, &cb)| {
                let cov = uncovered.iter().filter(|&&tb| ((tb & cb).count_ones() as usize) >= t).count();
                (cov, ci)
            })
            .max_by_key(|&(cov, _)| cov)
            .unwrap_or((0, 0));
        if best.0 == 0 {
            break;
        }
        let cb = cand_bits[best.1];
        chosen.push(candidates[best.1].clone());
        uncovered.retain(|&tb| ((tb & cb).count_ones() as usize) < t);
    }

    System { n, k, guarantee_t: t, guarantee_m: m, lines: chosen }
}

/// Podstawienie własnych liczb pod system (szablon pozycji).
/// Zwraca zakłady jako listy liczb.
pub fn substitute(nums: &[u8], sys: &System) -> Vec<Vec<u8>> {
    sys.lines
        .iter()
        .map(|line| line.iter().map(|&i| nums[i]).collect())
        .collect()
}

/// Weryfikacja gwarancji systemu: czy dla każdej m-kombinacji z n
/// istnieje zakład z co najmniej t wspólnymi.
/// Wyczerpująca, gdy C(n,m) <= exhaustive_limit; inaczej losowe próbkowanie
/// (deterministyczny PRNG).
pub fn verify_system(sys: &System, exhaustive_limit: usize, samples: u64) -> (bool, u64, u64) {
    let to_bits = |c: &[usize]| -> u128 { c.iter().fold(0u128, |a, &i| a | (1 << i)) };
    let lines: Vec<u128> = sys.lines.iter().map(|l| to_bits(l)).collect();
    let t = sys.guarantee_t;

    let total_targets = choose(sys.n, sys.guarantee_m);
    let mut checked = 0u64;
    let mut bad = 0u64;

    let check_target = |tb: u128| -> bool { lines.iter().any(|&lb| ((lb & tb).count_ones() as usize) >= t) };

    if total_targets <= exhaustive_limit {
        for tg in all_combos(sys.n, sys.guarantee_m) {
            checked += 1;
            if !check_target(to_bits(&tg)) {
                bad += 1;
            }
        }
    } else {
        // deterministyczne próbkowanie (xorshift)
        let mut state = 0x9E3779B97F4A7C15u64;
        for _i in 0..samples {
            // losowa m-kombinacja
            let take = sys.guarantee_m;
            let mut taken = 0usize;
            let mut tb = 0u128;
            for idx in 0..sys.n {
                if taken == take {
                    break;
                }
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let remaining = take - taken;
                let left = sys.n - idx;
                if (state % left as u64) < remaining as u64 {
                    tb |= 1u128 << idx;
                    taken += 1;
                }
            }
            checked += 1;
            if !check_target(tb) {
                bad += 1;
            }
        }
    }
    (bad == 0, bad, checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_combos_count() {
        assert_eq!(all_combos(5, 3).len(), 10);
        assert_eq!(all_combos(6, 2).len(), 15);
        assert_eq!(all_combos(4, 4).len(), 1);
        assert_eq!(all_combos(3, 5).len(), 0);
        let c = all_combos(4, 2);
        assert_eq!(c[0], vec![0, 1]);
        assert_eq!(c.last().unwrap(), &vec![2, 3]);
    }

    #[test]
    fn full_system_count() {
        let s = full_system(10, 5);
        assert_eq!(s.lines.len(), 252);
        for l in &s.lines {
            assert_eq!(l.len(), 5);
        }
    }

    #[test]
    fn abbreviated_verify() {
        let s = abbreviated_system(6, 3, 2, 3);
        assert!(!s.lines.is_empty());
        let (ok, bad, _chk) = verify_system(&s, 100000, 0);
        assert_eq!(bad, 0);
        assert!(ok, "system musi spełniać gwarancję");
    }

    #[test]
    fn substitution() {
        let s = full_system(3, 2);
        let lines = substitute(&[10, 20, 30], &s);
        assert_eq!(lines.len(), 3);
        assert!(lines.contains(&vec![10, 20]));
    }
}
