# Tasks

## 1. Próba mDNS

- [ ] 1.1 Napisać w `spikes/mdns` mały program ogłaszający i szukający usługi przez `mdns-sd` (design D1). Weryfikacja: na macOS, Windows i Linuksie działa razem z usługą systemową wykrycie w obie strony między dwoma komputerami, dwie kopie na jednym komputerze i zniknięcie po wyłączeniu; wyniki wpisane do `design.md`. Niepowodzenie na którymś systemie zatrzymuje dalsze zadania do decyzji użytkownika.

## 2. Format i serwer

- [ ] 2.1 Dodać typy JSON w `sync_api.rs` z zamianą na typy rdzenia i ścisłym odczytem (design D4, D5) oraz `docs/sync-api.json`. Weryfikacja: testy zapisu i odczytu migawki ze wszystkimi polami, odrzucenia każdego brakującego pola i nieznanego pola oraz zgodności przykładów ze schematem.
- [ ] 2.2 Dodać serwer HTTP jako subskrypcję (design D3, D6). Weryfikacja: testy przez `127.0.0.1` każdego żądania i rodzaju błędu, zgodności odpowiedzi z OpenAPI, odmowy `POST` bez `application/json` i nieznanej metody oraz zamknięcia portu po końcu subskrypcji.
- [ ] 2.3 Dodać ogłaszanie i szukanie przez mDNS z identyfikatorem kopii (design D1, D2). Weryfikacja: testy nazwy stanowiska z 32 polskich znaków, pustej nazwy i pominięcia własnego logu; test, że błąd mDNS nie zatrzymuje serwera.

## 3. Klient

- [ ] 3.1 Dodać klienta pobierania logu i wysyłki profili (design D7). Weryfikacja: testy z serwerem z 2.2: pobranie, zerwanie w trakcie, niezgodny format z obiema wersjami w błędzie, zgoda i ponowna wysyłka oraz niepoprawny adres.

## 4. Menu i okna

- [ ] 4.1 Dodać menu Synchronizacja w pasku i menu macOS, udostępnianie, okno z adresami i stan na pasku stanu, z tłumaczeniami pl i en. Weryfikacja: testy `App` kolejności menu i scenariuszy wymagań o menu, czasie udostępniania i informacji o udostępnianiu.
- [ ] 4.2 Dodać okno „Logi w sieci” z listą, adresem ręcznym i zapamiętaniem adresu. Weryfikacja: testy `App` listy, podpowiedzi przy pustej liście, błędnego adresu i odczytu ustawień bez nowego pola.
- [ ] 4.3 Dodać pobranie logu z oknem zgody i raportem. Weryfikacja: testy `App` scenariuszy wymagań „Pobranie logu” i „Zgoda na kopie i duplikaty profili”, w tym odświeżenia okna Log.
- [ ] 4.4 Dodać wybór i wysyłkę profili z oknem zgody i listą niezgodności. Weryfikacja: testy `App` scenariuszy wymagania „Wysłanie profili”, w tym odświeżenia listy na slave.
- [ ] 4.5 Zapisywać wpisy `journal()` i wpisy sieciowe do Dziennika. Weryfikacja: testy treści i poziomu wpisów ze wszystkich scenariuszy wymagania „Wpisy sieciowe synchronizacji w Dzienniku” oraz wpisów importu i odrzuconych profili.

## 5. Paczka i dokumentacja

- [ ] 5.1 Rozszerzyć opis zgody w `Info.plist` o synchronizację logów i opisać w README udostępnianie, adres ręczny, VPN, zapory, brak zabezpieczeń i `docs/sync-api.json`; uzupełnić Pomoc i `CHANGELOG.md`. Weryfikacja: paczka macOS pokazuje nowy opis przy pytaniu o zgodę, a opis kroków zgadza się z programem.

## 6. Sprawdzenie całości

- [ ] 6.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-log-sync-network --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [ ] 6.2 Ręcznie na dwóch komputerach: wysłać profil na slave, zapisać w nim QSO, pobrać log, zmienić profil na slave, dodać QSO i pobrać ponownie z kopią; powtórzyć pobranie po wpisanym adresie. Weryfikacja: liczby raportów zgodne ze scenariuszami `log-sync`, wynik zapisany w opisie przeglądu.

## Workflow follow-up

- Wdrożyć po `add-log-sync-import` i zarchiwizować po niej.
- Osobne zmiany: zabezpieczenie dostępu i szyfrowanie, okno grupy QSO.
