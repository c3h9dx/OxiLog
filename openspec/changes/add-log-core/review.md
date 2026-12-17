# Notatki do przeglądu zmiany add-log-core

Wyniki sprawdzeń ręcznych, do przeniesienia do opisu przeglądu (PR).

## 9.8 Kryteria pracy z oknem (macOS)

| Kryterium | Wynik |
|---|---|
| Wpis QSO z samej klawiatury (Tab między polami, Enter zapisuje) | spełnione |
| Okno operatora (menu „Operator → Zmień operatora…”, ⌘O, brak zamknięcia przez Esc, wymuszenie przy multi-op) | spełnione |
| Polskie znaki w polach (np. „sp5zażółć” zapisane jako „SP5ZAŻÓŁĆ”) | spełnione |
| Zapis i odtworzenie położenia i rozmiaru głównego okna po ponownym uruchomieniu | spełnione |

Dokowanie paneli i okna pływające: poza zakresem (przyszła zmiana „Środowisko pracy”).

## 9.7 Czytnik ekranu (VoiceOver, macOS)

Spełnione po poprawce. Pierwsze sprawdzenie: VoiceOver czytał panele jako „unknown” (rola `Pane` z egui wystawiana przez AccessKit jako `AXUnknown`). Po nadaniu panelom roli grupy i nazw („Wpis QSO”, „Profile QSO”, „Podgląd QSO”, „Lista QSO”, „Menu”, „Pasek stanu”) oraz nazw przyciskom wyboru profilu VoiceOver odczytuje etykiety i wartości pól wpisu, panelu Profili QSO i okna operatora.

## 10.1 Pakowanie

`cargo packager --release -p hlog-app` tworzy `target/release/HLog.app` (identyfikator `pl.hlog.desktop`); menu aplikacji nazywa się „HLog”. Obraz `.dmg` nie jest tworzony: wymaga uprawnień do sterowania Finderem.

## 10.2 Test integracyjny z paczki (macOS)

Przeprowadzony na `HLog.app` na nowym logu SQLite. Wszystkie kroki przeszły:

| Krok | Wynik |
|---|---|
| Utworzenie logu (wybór SQLite, systemowe okno „Zapisz”) | spełnione |
| Profile QSO „Domyślny” i „SOTA SP/BZ-001”, aktywacja SOTA | spełnione; znaki i referencje zapisane wielkimi literami |
| QSO z nadpisanym lokatorem | spełnione; pole oznaczone jako nadpisane, z przyciskiem cofnięcia |
| Edycja profilu (QTH) | spełnione; potwierdzenie dla 1 QSO, QSO dziedziczy nową wartość |
| Blokada profilu i jej zdjęcie | spełnione; pola tylko do odczytu, zapis, przywracanie i usuwanie nieaktywne |
| Zmiana operatora (menu „Operator”) | spełnione; nowe QSO mają operatora SP9ABC |
| Usunięcie profilu z zachowaniem QSO | spełnione; 2 QSO zostały z danymi stacji przepisanymi do QSO |
| Usunięcie profilu razem z QSO | spełnione; drugie potwierdzenie z ostrzeżeniem, usunięto profil i 1 QSO |
| Zamknięcie i ponowne otwarcie logu | spełnione; 2 QSO, operator i dane stacji zachowane |

Znalezione i poprawione w trakcie: pola danych stacji (wpis i podgląd) miały 40 px szerokości, bo `Grid` nie poszerza pola do `desired_width`; rozmiar jest teraz wymuszony (150 px).

Uwagi na później (zgodne ze specyfikacją, poza zakresem): pasmo nie jest wyliczane z częstotliwości, więc przy samej częstotliwości kolumna „Pasmo” jest pusta.
