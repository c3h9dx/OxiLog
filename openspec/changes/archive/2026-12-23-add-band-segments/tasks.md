# Tasks

## 1. Granice pasm w rdzeniu (D1–D3)

- [x] 1.1 Nowy moduł `crates/core/src/segments.rs`: granice pasma, tabela domyślna, kontrola poprawności, segment dla częstotliwości i sprawdzenie „w granicach”. Weryfikacja: testy: tabela domyślna mieści się w `BANDS` i przechodzi własną kontrolę, wartości 30M i 40M ze specyfikacji, granica segmentów, pusty segment, 10150,0 kHz jako cyfrowe, zła kolejność i wartość spoza pasma odrzucone, pasmo spoza tabeli zawsze w granicach.
- [x] 1.2 Lista częstotliwości FT8 i FT4 z dopasowaniem do 3 kHz. Weryfikacja: testy: każda częstotliwość daje swoją emisję, 3574,0 daje FT8, a 3575,5 FT4, 7077,1 nie pasuje, 7047,5 daje FT4.

## 2. Emisja i granice spotu (D3–D5)

- [x] 2.1 W `spot.rs`: pole emisji podanej wprost i pole „w granicach”, usunięcie `BAND_PLAN`, `SpotList` z bieżącą tabelą, ustalanie obu wartości przy dodaniu i od nowa po zmianie tabeli; `wsjtx.rs` podaje emisję wprost. Weryfikacja: testy: scenariusze „FT8 z komentarza”, „Emisja z części pasma”, „Komentarz ważniejszy od częstotliwości”, „Trzy segmenty”, „Pasmo spoza tabeli QRG”; zmiana tabeli zmienia emisję i granice spotów z listy, a emisji z komentarza i WSJT-X nie rusza; dotychczasowe testy `spot_mode` poprawione do nowych reguł.
- [x] 2.2 `DIGI` w dozwolonych emisjach zawodów. Weryfikacja: testy: definicja z samym RTTY dopuszcza `DIGI`, definicja CW + SSB nie, a wpisane w New QSO „DIGI” nadal nie jest emisją z listy.
- [x] 2.3 Wybranie spotu `DIGI` (Cluster, Band Mapa, skok) nie zmienia emisji w New QSO ani w radiu: `apply_spot` i `open_spot`. Weryfikacja: testy na `App`: scenariusz „Spot z emisją DIGI”, to samo przy bieżącym CW, polecenie do radia bez emisji; spot w CW działa jak dotąd.

## 3. Ustawienia i karta QRG (D1, D10, D11)

- [x] 3.1 W `settings.rs` mapa zmienionych pasm i metoda zwracająca obowiązującą tabelę; niepoprawny wpis w pliku daje wartości domyślne pasma i WARN. Weryfikacja: testy: brak pola daje domyślne, zapis i odczyt zachowują zmianę, scenariusz „Błąd w pliku ustawień” razem z wpisem w Dzienniku.
- [x] 3.2 Tabela przekazywana do `SpotList` przy starcie i po każdej zmianie, z ponowną oceną oznaczeń trybu Standard (`marks_stale`). Weryfikacja: test na `App`: po zmianie końca CW spot z listy ma nową emisję i nowe oznaczenie bez nowego spotu.
- [x] 3.3 Karta QRG: `SettingsTab`, wiersze z czterema polami, czerwona ramka i przyczyna błędu, przycisk przywracania, teksty w `pl.ftl` i `en.ftl`. Weryfikacja: testy na `App`: scenariusze z wymagań „Karta QRG”, „Kontrola granic pasm” i „Przywracanie domyślnych granic pasm”; karta rysuje się po polsku i angielsku; test zgodności kluczy tłumaczeń przechodzi.
- [x] 3.4 Wpisy INFO po opuszczeniu karty, zamknięciu Ustawień i programu oraz po przywróceniu, po angielsku. Weryfikacja: testy wszystkich scenariuszy wymagania „Granice pasm w Dzienniku”, w tym jeden wpis po wpisaniu wartości cyfra po cyfrze.
- [x] 3.5 README: karta QRG, znaczenie czterech częstotliwości, zasięg granic i przykład z końcem 40 m 7200 i 7300. Weryfikacja: nazwy i wartości zgodne z programem.

## 4. Cluster i Band Mapa w granicach (D5–D7)

- [x] 4.1 Okno Cluster ukrywa spoty spoza granic. Weryfikacja: testy scenariuszy wymagania „Spoty poza granicami pasm”; spot 432 200,0 kHz widoczny; wyróżnienie w oknie DX-pedition bez zmian.
- [x] 4.2 `band_of` z granicami z tabeli, znacznik na krańcu skali przy częstotliwości poza granicami. Weryfikacja: testy: „Koniec pasma z karty QRG”, „Największe oddalenie”, „Radio powyżej końca pasma”, kliknięcie w kraniec skali nie przestraja radia poza granicę, 70CM bez zmian.
- [x] 4.3 Pomijanie spotów spoza granic w `visible_spots` i `next_station`, `DIGI` w `mode_fits`. Weryfikacja: testy: „Stacja przeszła poza granicę”, „Poszerzenie granic”, „Czyszczenie spotów spoza granic”, „Nieznana emisja cyfrowa”, „Stacja poza granicami pasma”, „Duplikat bez nazwy emisji”.
- [x] 4.4 README, część „DX Cluster”: kolejność ustalania emisji, DIGI, ukrywanie spotów, ograniczenie 7074–7077 kHz. Weryfikacja: opis zgodny z testami z 1.2 i 2.1.

## 5. Kolory w zawodach (D8, D9)

- [x] 5.1 W `contest/state.rs` ocena punktów spotu z danymi własnej stacji z aktywnego profilu; `SpotMark` z polami „da punkty” i „nowy mnożnik”. Weryfikacja: testy: scenariusze wymagania „Punkty spotu”, „Mnożnik bez punktów”, UBA DX z regułą 0 punktów, „Emisja cyfrowa w zawodach”; dotychczasowe testy mnożników przechodzą.
- [x] 5.2 Cluster: czerwony znak tylko dla stacji dającej punkty, zielony wiersz bez zmian. Weryfikacja: testy zmienionych scenariuszy wymagania „Oznaczenia spotów w trybie Contest”.
- [x] 5.3 Band Mapa: czerwony podpis i zielona ramka z tej samej oceny, bez pomarańczowego w zawodach; tryb Standard bez zmian. Weryfikacja: testy: oznaczenia dla czterech przypadków (punkty, mnożnik, oba, duplikat), ramka przy zaznaczonym i starym spocie, kontrast ramki z tłem w obu wyglądach, ramki dwóch sąsiednich podpisów się nie stykają.
- [x] 5.4 README i opis modułu `bandmap.rs`: kolory w trybie Contest w Clusterze i na Band Mapie. Weryfikacja: opis zgodny ze specyfikacją.

## 6. Sprawdzenie całości

- [x] 6.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-band-segments --strict` bez błędów.
- [x] 6.2 Ręcznie na kopii danych, w wyglądzie jasnym i ciemnym oraz w trybie jednookienkowym i wielookienkowym: karta QRG w wąskim oknie, zmiana końca 40 m na 7300 i z powrotem widoczna od razu w Clusterze i na Band Mapie, zawody z regułą pasmo + emisja i skok Ctrl+↑ przez duplikat bez nazwy emisji, czytelność ramek przy gęstych spotach. Weryfikacja: opisany wynik każdego punktu.
