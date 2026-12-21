# Menu Pomoc z Dziennikiem i menu Contest

## Uzasadnienie

Menu Okno zbiera dziś okna robocze, Dziennik, tryb okien, przełącznik Standard/Contest i wygląd. Dziennik służy do diagnostyki, a przełącznik zmienia sposób pracy, a nie okna. Na macOS nie ma też menu Pomoc, więc pomocnicze polecenia nie mają stałego miejsca.

## Zakres zmian

- Nowe menu **Pomoc** na macOS (ostatnie, po menu Okno) z poleceniem **Dziennik**. Na Windows i Linuksie istniejące menu Pomoc dostaje pozycję **Dziennik** pod „O programie OxiLog”.
- Pozycja **Dziennik** znika z menu Okno. Zachowuje znacznik otwartego okna, działa bez otwartego logu i nadal otwiera osobne okno systemowe.
- Menu **Contest** (dodane w add-contest-cabrillo-export z eksportem Cabrillo; ta sama nazwa w obu językach) dostaje na początku polecenie **Przełącz tryb Standard / Contest** ze skrótem Ctrl+L (Cmd+L na macOS). Polecenie znika z menu Okno i, jak dotąd, wymaga otwartego logu.
- Kolejność menu: na Windows i Linuksie Log, Operator, Contest, Dyplomy, Okno, Ustawienia, Pomoc; na macOS OxiLog, Log, Operator, Contest, Dyplomy, Okno, Pomoc.
- „O programie OxiLog” na macOS zostaje w menu OxiLog, zgodnie z konwencją systemu. Okno wyniku zawodów „Contest” zostaje w menu Okno, jak pozostałe okna robocze.

## Funkcje

### Nowe funkcje

### Zmieniane funkcje

- `app-log` — okno Dziennik otwierane z menu Pomoc zamiast z menu Okno.
- `contests` — przełączanie trybu Standard/Contest z menu Contest.
- `workspace-windows` — zestaw i kolejność menu okna głównego na każdym systemie.

## Wpływ

Zmiana dotyczy `menubar.rs` (lista menu i pozycje paska), `menu_macos.rs` (nowe podmenu Contest i Pomoc, aktywność pozycji zależnych od logu, znacznik Dziennika), tłumaczeń PL/EN (nazwa menu Contest), testów odwołujących się do indeksów menu i instrukcji w README. Nie zmienia poleceń, skrótów, okien ani zapisanych ustawień.
