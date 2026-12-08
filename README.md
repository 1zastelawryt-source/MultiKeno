# MultiPairs — odpowiednik funkcjonalny klasycznego programu MultiPairs

Nowoczesna aplikacja Windows do analizy wyników gier liczbowych — pełny zestaw
funkcji klasycznego programu MultiPairs: **25 analiz**, **Kalkulatory**,
**Losowania**, interfejs z siatką przycisków Analiza 01–25 i przyciskiem KONIEC.

Zbudowany od podstaw na nowoczesnym stosie (Rust + egui), z naciskiem na
szybkość: bitboardy `u128`, bitsety wystąpień z inkrementalnym AND,
pełny paralelizm (rayon, wszystkie rdzenie CPU) — **bez utraty dokładności**
(arytmetyka całkowitoliczbowa, popcount = dokładne zliczenie).

## Analizy

| Nr | Analiza | Opis |
|----|---------|------|
| 01 | Wystąpienia pojedynczych liczb | wystąpienia, przerwy, serie, ostatnie wystąpienie każdej liczby |
| 02 | Para liczb | losowania z kompletem pary + przerwy i serie |
| 03 | Trójka liczb | jw. dla trójki |
| 04 | Podobne losowania | losowania o wspólnej liczbie trafień z bazowym |
| 05 | Mapa rozkładu liczb | losowania × liczby, sumy kolumn |
| 06 | Sortowanie liczb + TESTER | ranking wg kryteriów (wystąpienia, przerwy, serie) |
| 07 | Sortowanie par | ranking par wg kryteriów |
| 08 | Sortowanie trójek | ranking trójek wg kryteriów |
| 09 | System 3-skreśleniowy | skuteczność 16 własnych piątek, histogram trafień |
| 10 | Dziesiątka i pewniaki | test 10 liczb + ranking liczb o najdłuższej przerwie |
| 11 | Testowanie zestawu | „szukaj pomiędzy x..y trafień", zdarzenia, przerwy |
| 12 | Testowanie losowań | suma, parzyste, niskie/wysokie, powtórzenia |
| 13 | Najlepsza metoda typowania | symulacja hot/cold/gap na historii |
| 14 | Trendy liczb | wzorce przerw jednej liczby, histogram, powtórzenia |
| 15 | Trendy zestawu | sekwencja trafień, powtarzające się wzorce |
| 16 | Analiza czwórek | ranking czwórek wg wystąpień |
| 17 | Analiza piątek | ranking piątek wg wystąpień |
| 18 | Piramida | rozszerzanie zbioru o najczęściej współwystępujące liczby |
| 19 | Układy 6–10 liczb | ranking szóstek…dziesiątek (na własnym zbiorze liczb) |
| 20 | Sortowanie zestawów | ranking wielu zestawów wg kryteriów |
| 21 | Liczby po liczbach | co pada w losowaniu po wystąpieniu danej liczby |
| 22 | Grupowanie co x losowań | wystąpienia w blokach, serie blokowe |
| 23 | Przerwy liczb | przerwy każdej liczby + histogram wybranej |
| 24 | Tworzenie systemów | pełne i skrócone (gwarancja t/m), podstawianie liczb |
| 25 | Testowanie kosztów gry | trafienia, wygrane, koszt, saldo, progresja stawek |

Dodatkowo: **Kalkulatory** (koszt systemu, prawdopodobieństwa trafień,
wartość oczekiwana, próg opłacalności) i **Losowania** (przegląd, dopisywanie,
edycja, import plików, aktualizacja z internetu — lotto.pl, zmiana gry).

Obsługiwane gry: Multi Multi, Mini Lotto, Lotto, Lotto Plus, Keno (20/70),
Kaskada, Ekstra Pensja, Ekstra Premia, Eurojackpot, Szybkie 600.

## Uruchomienie

Gotowy plik: `MultiPairs.exe` (samodzielny, bez instalacji).
Baza losowań zapisywana jest do `baza.json` obok programu.

Format importu losowań (moduł Losowania):

```
nr;DD.MM.RRRR;liczby po przecinku
np.:  1425010;01.02.2024;2,3,9,13,14,17,23,24,26,27,31,38,42,43,49,52,53,55,61,63
```

Numery i daty są opcjonalne — można wkleić same zestawy liczb (po jednej linii).

## Budowanie ze źródeł

Wymagania: Rust (https://rustup.rs).

```
cargo build --release -p mp-app        # natywnie na Windows (MSVC)
# lub cross-kompilacja z Linuxa:
cargo install cargo-zigbuild
pip install ziglang
cargo zigbuild --release --target x86_64-pc-windows-gnu
```

Wynik: `target/x86_64-pc-windows-gnu/release/MultiPairs.exe`.

## Struktura projektu

- `mp-core` — silnik obliczeniowy (wszystkie analizy, systemy, tabele wygranych,
  prawdopodobieństwa, import/eksport, aktualizacja z sieci). Testy jednostkowe:
  `cargo test -p mp-core`.
- `mp-app` — GUI (egui): menu z przyciskami Analiza 01–25, Kalkulatory,
  Losowania, KONIEC; obliczenia wykonywane w tle — interfejs nie blokuje się.

## Wydajność (referencyjnie, 30 000 losowań Keno 20/70, 4 wątki)

- Analiza 01: ~8 ms
- Pary (07): ~35 ms; Trójki (08): ~58 ms; Czwórki (16): ~0,7 s
- Piątki (17): ~10 s; Dziesiątki na 30 liczbach (19): ~6,6 s

Na współczesnym sprzęcie z większą liczbą rdzeni czasy są odpowiednio krótsze.

## Uwagi

Program jest niezależną implementacją funkcjonalności opisanych w publicznej
dokumentacji MultiPairs (multipasko.pl). Tabele wygranych (Keno, Multi Multi,
Lotto) mają charakter konfiguracyjny — zweryfikuj je z aktualnym regulaminem
gier przed użyciem analizy 25 i kalkulatorów.
