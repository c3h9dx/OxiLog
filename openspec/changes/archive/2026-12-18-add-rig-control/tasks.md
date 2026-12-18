# Tasks

## 1. Rdzeń: pasma i emisje (D4)

- [x] 1.1 Dodać w `crates/core` `band_for_freq` (zakresy pasm ADIF) oraz odwzorowania emisji Hamlib → log i log → Hamlib przy przestrajaniu. Weryfikacja: testy: 14 025 000 Hz → 20M, 7 012 500 → 40M, 5 357 000 → 60M, 144 300 000 → 2M, 10 120 000 → 30M, częstotliwość poza pasmami (np. 10 000 000) → brak; USB/LSB → SSB, CWR → CW, PKTUSB → brak; SSB na 7 MHz → LSB, na 14 MHz → USB, FT8 → PKTUSB.
- [x] 1.2 Pole pasma w New QSO wypełnia się z częstotliwości także przy ręcznym wpisie częstotliwości, gdy pasmo jest puste albo nie pasuje do częstotliwości. Weryfikacja: test stanu `Entry`; ręcznie: wpis 7012,5 kHz ustawia 40M.

## 2. Klient rigctld (D1, D2)

- [x] 2.1 Moduł `rig` w `crates/app`: zadanie tokio z odczytem `f`/`m` co `poll_ms`, limitem odpowiedzi 1 s, zgłaszaniem `State` tylko przy zmianie, kolejką `Tune` i ponownym łączeniem (2, 4, 8, 10 s). Weryfikacja: testy z udawanym `rigctld` na lokalnym porcie TCP: odczyt wartości, brak zdarzeń bez zmiany, zmiana częstotliwości daje jedno zdarzenie, `Tune` wysyła `F` i `M`, zerwanie połączenia daje `Disconnected`, a ponowne uruchomienie serwera wznawia odczyt.
- [x] 2.2 Stan radia w aplikacji i podążanie New QSO za radiem z regułą „ostatniej wartości z radia” (D3). Weryfikacja: testy stanu: zmiana w radiu nadpisuje pola, ręczny wpis przetrwa kolejne odczyty bez zmiany, następna zmiana w radiu go nadpisuje; emisja cyfrowa nie zmienia pola emisji.

## 3. Ustawienia i pasek stanu (D5)

- [x] 3.1 Karta Radio w Ustawieniach (`Settings.rig`, domyślnie wyłączone) z działaniem od razu; element radia w pasku stanu okna głównego; tłumaczenia pl i en. Weryfikacja: test odczytu starego `settings.ron` bez pola `rig`; test kluczy tłumaczeń; ręcznie scenariusz „Włączenie sterowania”.
- [x] 3.2 Sprawdzenie z prawdziwym `rigctld`: model testowy Hamlib (`rigctld -m 1`, radio udawane) albo radio użytkownika. Scenariusze „Połączenie przy starcie”, „Restart rigctld”, „Brak połączenia”, „Zmiana pasma w radiu” (przez `rigctl -m 2 F ...`), „Wpis z innego pasma”, „Przejście na SSB”, „Tryb cyfrowy”. Bezczynność: przy stałej częstotliwości radia brak przerysowań interfejsu (pomiar `ps`, CPU bliskie zera poza zadaniem sieciowym). README: instalacja Hamlib, uruchomienie `rigctld`, współdzielenie z programami cyfrowymi. Weryfikacja: wyniki zapisane w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Przestrajanie radia z kliknięcia spotu powstanie w `add-dx-cluster` i `add-band-map`.
- Nadawanie CW przez `rigctld` powstanie w `add-entry-layouts`.
