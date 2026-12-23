# Zadania

## 1. Karty i zakładki

- [x] 1.1 Zmienić zestaw i kolejność kart: nazwa stanowiska z multi-op na karcie Ogólne, wspólna karta Pasma i emisje, bez kart Stanowisko, Emisje i QRG (D2); tłumaczenia pl i en; opis kart w README. Weryfikacja: testy scenariuszy „Pierwsze otwarcie Ustawień”, „Ustawienie nazwy stanowiska”, „Zbyt długa nazwa”, „Opuszczenie karty z błędem” i „Wpis po zmianie” przechodzą na nowych kartach.
- [x] 1.2 Zastąpić przyciski kart zakładkami z podkreśleniem w jednym rzędzie z przewijaniem i poszerzyć osobne okno (D1, D3). Weryfikacja: test, że w domyślnym rozmiarze w obu trybach okien, po polsku i angielsku, wszystkie zakładki mieszczą się w całości, oraz test scenariusza „Zwężone okno”.

## 2. Karta Profile QSO

- [x] 2.1 Zmienić znaczenie `editor` na profil pokazany na karcie: wybór przy wejściu, po zapisie, utworzeniu, usunięciu i odświeżeniu listy; usunąć go z obsługi okien dialogowych, Esc i skrótów (D5). Weryfikacja: testy czterech scenariuszy „Profil pokazany na karcie Profile QSO” i odświeżenia listy ze zmianami i bez nich.
- [x] 2.2 Narysować listę po lewej i pola po prawej, usunąć okno „Profil QSO” i jego nieużywane tłumaczenia; opis w README (D4). Weryfikacja: testy scenariuszy „Wybór profilu do edycji”, „Zmiana aktywnego profilu” i „Wiele profili” oraz widoczność przycisków w domyślnym rozmiarze w obu trybach.
- [x] 2.3 Dodać pytanie o niezapisane zmiany i blokadę poleceń przy zmianach (D6). Weryfikacja: testy wszystkich scenariuszy „Niezapisane zmiany Profilu QSO” i „Blokada po zapisie”, w tym zamknięcia osobnego okna przyciskiem systemowym i Esc.

## 3. Sprawdzenie całości

- [x] 3.1 Sprawdzić ręcznie wszystkie karty w obu trybach okien, obu wyglądach i obu językach, w tym edycję profilu z powiązanymi QSO i profil zablokowany. Weryfikacja: zakładki są w jednym rzędzie, a pola i przyciski nie są ucięte.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate reorganize-settings-tabs --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Przed wdrożeniem `add-station-presence` zmienić w jej planie kartę Stanowisko na własną kartę.
