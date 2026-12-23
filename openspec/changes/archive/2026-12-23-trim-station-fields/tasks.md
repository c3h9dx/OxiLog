# Tasks

Przed rozpoczęciem: `add-log-sync-network` jest ukończona (design D7).

## 1. Pola stacji i baza (D1, D2)

- [x] 1.1 Usunąć sześć pól z `STATION_FIELDS`, znacznik `protected` i zależne od niego funkcje; objąć `my_sig` i `my_sig_info` regułami pozostałych pól. Zmienić kolumny `qso_profile` i `qso` oraz widok `qso_effective` w istniejących plikach migracji. Weryfikacja: testy zgodności listy z migracjami i specyfikacją; test, że w QSO z profilem nie da się nadpisać żadnego z 16 pól; scenariusze „Inny program z profilu” i „Nadpisanie mocy”.
- [x] 1.2 Dodać moc do `NewQso`, `Qso` i `QsoEdit` z walidacją, zapisem i odczytem. Weryfikacja: testy rdzenia scenariuszy „Moc wpisana przy QSO”, „Poprawka mocy w Edycji QSO”, „Niepoprawna moc”, „Moc przy operacjach na profilu”, „Nadpisana moc” i „Zmiana mocy po wysłaniu”.
- [x] 1.3 Dostosować porównanie i zapis w `log-sync`. Weryfikacja: testy `sync`: różna moc daje niezgodne QSO z `TX_PWR` w różnicach, nowe QSO przenosi moc, a profile porównywane są po 16 polach.
- [x] 1.4 Zaktualizować `docs/schema.md`: tabela pól stacji, moc w tabeli `qso`, opis widoku. Weryfikacja: opis zgodny z migracjami.

## 2. ADIF i WSJT-X (D4, D6)

- [x] 2.1 Usunąć odwzorowanie pięciu pól i przeliczanie współrzędnych, a `TX_PWR` zapisywać jako moc QSO. Weryfikacja: testy scenariuszy „Import i eksport mocy”, „Moc tekstem” i „Sprzęt i współrzędne z innego programu”.
- [x] 2.2 Dopasowywać profil w Auto po 16 polach. Weryfikacja: test „każde pole różnicuje profil” rozszerzony do 16 pól; scenariusze „Zgodny profil mimo różnej mocy”, „Różny inny program” i „Różny sprzęt w jednym profilu”; test wpisu WARN dla `MY_SIG` przy wskazanym profilu.
- [x] 2.3 Dostosować zapis z `LoggedADIF` i ostrzeżenie w Dzienniku. Weryfikacja: test scenariusza „Moc i radio w rekordzie”; testy treści ostrzeżenia bez części `applied` i braku ostrzeżenia dla samej mocy.
- [x] 2.4 Poprawić w README, „Import i eksport ADIF” i część o WSJT-X: 16 pól, moc, pola dodatkowe. Weryfikacja: opis zgodny ze specyfikacją.

## 3. Interfejs i mapa (D3)

- [x] 3.1 Edytor profilu bez sześciu pól i nowe etykiety `MY_SIG` i `MY_SIG_INFO`, z tłumaczeniami pl i en. Weryfikacja: test zgodności kluczy tłumaczeń bez kluczy pól usuniętych; test etykiet w obu językach.
- [x] 3.2 Moc w New QSO i Edycji QSO, dane stacji tylko do odczytu przy profilu, bez przycisku ↺ i z poprawionymi podpowiedziami. Weryfikacja: testy `App` scenariuszy „Moc wpisana przy QSO”, „Moc wpisana przed wejściem w zawody”, „Dane stacji w Edycji QSO” i „Cofnięcie nadpisania w Edycji QSO”; ręcznie wygląd sekcji w obu oknach.
- [x] 3.3 Pozycja stacji na mapie tylko z lokatora. Weryfikacja: testy `station_position` i scenariuszy wymagania „Pozycja własnej stacji”.
- [x] 3.4 Poprawić README: pola profilu, moc przy QSO, Edycja QSO i pozycja na mapie. Weryfikacja: opis zgodny ze specyfikacją i programem.

## 4. Zawody i API synchronizacji (D5, D7)

- [x] 4.1 Usunąć `from_profile` z mocy w obu definicjach ARRL DX i sześć nazw z `docs/contest-definitions.md`. Weryfikacja: testy `App` scenariuszy „Pierwsze QSO w ARRL DX”, „Kolejne QSO” i „Moc w wymianie”; test wczytania wszystkich definicji przechodzi.
- [x] 4.2 Zmienić typy w `sync_api.rs` i `docs/sync-api.json`: 16 pól stacji i moc w QSO. Weryfikacja: testy zgodności przykładów ze schematem oraz odrzucenia usuniętego pola i brakującej mocy.

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate trim-station-fields --strict`. Weryfikacja: wszystkie trzy przechodzą, a wyszukanie usuniętych nazw kolumn w `crates`, `contests` i `docs` znajduje je tylko w opisach i testach pól dodatkowych.

## Workflow follow-up

- Przy archiwizacji poprawić Purpose w `openspec/specs/qso-profiles/spec.md`: usunąć „sprzęt, moc”. Delta nie zmienia tej sekcji.
