# Propozycja

## Dlaczego

Na zawodach potrzebny jest inny zestaw okien niż w zwykłej pracy, np. okno Contest i duża Band Map zamiast Mapy i DXCC. Dziś program pamięta jeden układ na tryb okien (jedno- i wielookienkowy), więc po każdym przejściu między trybem Standard i Contest operator musi ręcznie otwierać, zamykać i układać okna.

## Co się zmienia

- Układ okien jest zapamiętywany osobno dla trybu pracy Standard i Contest, w każdym z trybów okien. Daje to cztery układy: Standard i Contest w trybie jednookienkowym oraz Standard i Contest w trybie wielookienkowym.
- Układ obejmuje to co dziś: które okna robocze są otwarte, ułożenie i proporcje ramek, położenie i rozmiar okien systemowych oraz okna głównego.
- Przejście w tryb Contest i powrót do Standard odtwarza układ zapisany dla nowego trybu pracy. Zmiany wprowadzone w jednym trybie nie zmieniają układu drugiego.
- Przy pierwszym wejściu w tryb Contest (brak zapisanego układu Contest) układ Contest zaczyna się od kopii bieżącego układu Standard, więc nic nie znika.
- Okna niezależne od pracy (Ustawienia, Edycja QSO, Dziennik) zachowują swój stan przy zmianie trybu pracy.

## Możliwości

### Nowe możliwości

Brak.

### Zmieniane możliwości

- `workspace-windows` — wymaganie „Zapamiętanie układu okien dla każdego trybu”: osobne układy dla trybu pracy Standard i Contest; nowe wymaganie „Pierwszy układ trybu Contest”.

## Wpływ

- `crates/app/src/settings.rs`: dwa nowe pola z układami trybu Contest w `settings.ron`; stare pliki ustawień działają bez zmian.
- `crates/app/src/windows.rs`: `Workspace` przełącza układ także według trybu pracy.
- `crates/app/src/app.rs`: przełączenie układu po zmianie trybu pracy.
- README: opis w sekcji o układzie Contest.
