# Propozycja: polecenie „Nowe zawody…”

## Why

Przełączenie w tryb Contest wchodzi od razu w zawody aktywnego profilu albo podpowiada profil z poprzedniej sesji. Kto zaczyna nowe zawody, musi pilnować, żeby nie dopisać QSO do starego profilu. Z trybu Contest nie da się też zacząć innych zawodów bez powrotu do Standard.

## What Changes

- **Nowa pozycja w menu Contest:** „Nowe zawody…”, pod przełącznikiem trybu, aktywna przy otwartym logu, bez skrótu klawiszowego.
- **Okno „Nowe zawody”:** takie jak po przełączeniu w tryb Contest, ale bez listy istniejących profili. Zostaje wybór zawodów i nazwa nowego profilu.
- **Zawsze nowy profil:** polecenie nigdy nie używa istniejącego profilu, także gdy aktywny profil pasuje do zawodów. Dane stacji kopiuje z aktywnego profilu, a `CONTEST_ID` bierze z definicji.
- **Działa też w trybie Contest:** program przechodzi wprost do nowych zawodów. Późniejszy powrót do Standard przywraca profil i filtry sprzed pierwszego wejścia w zawody.
- **Nazwa bez powtórzeń:** gdy proponowana nazwa, np. „CQ WW DX CW 2026”, jest już zajęta, program proponuje „CQ WW DX CW 2026 2”. Dotyczy to także opcji „Nowy profil” w dotychczasowym oknie „Zawody”.
- Poza zakresem: zmiana działania Ctrl+L, usuwanie i zmiana nazw profili, nowe definicje zawodów.

## Capabilities

### New Capabilities

### Modified Capabilities

- `contests`: polecenie „Nowe zawody…”, nowy profil przy każdym użyciu i przejście między zawodami.
- `app-log`: wpis o wczytaniu definicji także po poleceniu „Nowe zawody…”.

## Impact

- `crates/app`: `contest_app.rs`, okno wyboru w `ui.rs` i `main_dialogs.rs`, `state.rs` (polecenie), `menubar.rs`, `menu_macos.rs`, `locales/*.ftl`.
- `README.md`: opis polecenia.
- Bez zmian w `crates/core`, bazie, ustawieniach i zależnościach.
