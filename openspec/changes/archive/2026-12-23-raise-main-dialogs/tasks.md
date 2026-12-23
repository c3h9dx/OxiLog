# Tasks

## 1. Okno główne na wierzchu (D1–D3)

- [x] 1.1 Funkcja `main_dialogs` i prośba o uaktywnienie okna głównego w `after_update`. Weryfikacja: test każdego rodzaju okna dialogowego; testy na `App` sprawdzające zwrócone polecenia: otwarcie uaktywnia raz, następne komunikaty już nie, tryb jednookienkowy wcale; „Import ADIF po wyborze pliku”.
- [x] 1.2 Ponowne polecenie przy otwartym oknie dialogowym. Weryfikacja: testy „Ponowne wywołanie” dla wyboru zawodów, informacji o logu, eksportów i trwającego importu ADIF, z treścią okna bez zmian.
- [x] 1.3 Śledzenie aktywnego okna na wszystkich systemach i raport czekający na powrót do programu. Weryfikacja: testy obu scenariuszy raportu oraz raportu zamkniętego przed powrotem; istniejące testy skrótów zawodów przechodzą.

## 2. Okno Operator (D1, D2)

- [x] 2.1 Uaktywnienie okna i kursor w polu nowego operatora, także przy ponownym skrócie. Weryfikacja: testy na `App`: zmiana operatora, początek sesji multi-op, włączenie multi-op, „Ponowny skrót” z zachowanym znakiem i wyróżnieniem, tryb jednookienkowy tylko z fokusem pola; istniejące testy okna Operator przechodzą.

## 3. Sprawdzenie całości

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate raise-main-dialogs --strict` bez błędów.
- [x] 3.2 Ręcznie w programie w trybie wielookienkowym, z oknami Log i Mapa zasłaniającymi okno główne i ze zminimalizowanym oknem głównym: Ctrl/Cmd+O z wpisaniem znaku bez myszy, Ctrl/Cmd+L, informacje o logu, import i eksport ADIF, eksport SOTA i Cabrillo; każde także ponownie po przejściu do innego okna; raport z pobrania przy aktywnym OxiLogu i przy aktywnej przeglądarce. Weryfikacja: wynik potwierdzony przez operatora.
