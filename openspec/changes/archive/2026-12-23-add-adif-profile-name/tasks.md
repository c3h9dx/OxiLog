# Tasks

Przed rozpoczęciem: `trim-station-fields` jest wdrożona i zarchiwizowana.

## 1. Eksport i odczyt pola (D1–D3)

- [x] 1.1 Zapisywać `APP_OXILOG_PROFILE_NAME` w eksporcie do pliku. Weryfikacja: testy scenariuszy „Eksport QSO z profilem i bez profilu” (z polskimi literami i długością w bajtach) oraz „Wysyłka do serwisu” dla LoTW, eQSL i Club Log; eksport wybranych QSO też ma nazwę.
- [x] 1.2 Odczytywać nazwę w `to_qso` bez zapisywania jej w polach dodatkowych. Weryfikacja: testy nazwy ze spacjami na brzegach, pustej, powtórzonej i nieobecnej.

## 2. Import (D4)

- [x] 2.1 Dopasowywać profil po nazwie i danych stacji oraz tworzyć profil z nazwą z pliku. Weryfikacja: testy wszystkich scenariuszy wymagania „Nazwa Profilu QSO w imporcie Auto”; import drugiego pliku z zajętą nazwą i tymi samymi danymi nie tworzy kolejnego profilu; istniejące testy nazw dla rekordów bez pola przechodzą bez zmian.
- [x] 2.2 Pomijać nazwę przy wskazanym profilu. Weryfikacja: test scenariusza „Wskazany profil”, w tym brak pola w `extra_fields`.
- [x] 2.3 Sprawdzić eksport i import całego logu do nowego logu. Weryfikacja: test z kilkoma profilami, w tym dwoma o tych samych danych: nazwy profili, ich dane stacji i przypisanie każdego QSO są takie same, a podsumowanie w Dzienniku podaje poprawną liczbę utworzonych profili.

## 3. Teksty (D4)

- [x] 3.1 Uzupełnić opis trybu Auto w oknie importu, po polsku i angielsku, oraz README, „Import i eksport ADIF”: pole, dopasowanie po nazwie, QSO bez profilu, czego plik nie odtworzy i że nazwy profili są widoczne w pliku. Weryfikacja: test zgodności kluczy tłumaczeń przechodzi, a opis jest zgodny ze specyfikacją.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-adif-profile-name --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Archiwizować po `trim-station-fields`: wymaganie „Dopasowanie profilu w trybie Auto” zawiera już jej treść.
