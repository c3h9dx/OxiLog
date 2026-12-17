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

`cargo packager --release -p hamlog-app` tworzy `target/release/hamlog.app` (identyfikator `pl.hamlog.desktop`); menu aplikacji nazywa się „hamlog”. Obraz `.dmg` nie jest tworzony: wymaga uprawnień do sterowania Finderem.
