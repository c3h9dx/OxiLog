# Propozycja

## Dlaczego

Podczas zawodów HLog sygnalizuje nowe mnożniki przy wpisywaniu QSO i na spotach. Operator potrzebuje też podglądu, ile punktów i mnożników zgromadził od początku sesji.

## Co się zmienia

- Dodać okno robocze „Contest”, otwierane z menu Okno w obu trybach okien. Pokazuje nazwę aktywnych zawodów i profilu, liczbę zaliczonych QSO i duplikatów, sumę punktów QSO, liczbę i listę mnożników oraz bieżący wynik. Podsumowanie obejmuje także rozbicie na pasma.
- Liczyć wynik automatycznie z zapisanych QSO aktywnego profilu dla wybranych zawodów. Wynik aktualizuje się po zapisie, edycji i usunięciu QSO.
- Dostarczyć punktację dla CQ WW CW i SSB, ARRL DX CW i SSB, SP DX oraz IARU HF. Starsze i własne definicje bez punktacji nadal pokazują dostępne statystyki. Okno opisuje wynik jako szacunek z lokalnego logu.

## Możliwości

### Nowe możliwości

- `contest-scoring` — obliczanie bieżącej punktacji i prezentacja wyniku oraz zdobytych mnożników w oknie „Contest”.

### Zmieniane możliwości

## Wpływ

- `crates/core`: definicje RON, odczyt danych sesji i klasyfikacja QSO oraz mnożników.
- `crates/app`: tryb Contest, menu Okno, zapamiętywanie układu oraz tłumaczenia polskie i angielskie.
- Zależność od działającego trybu i pola profilu `CONTEST_ID` z `add-contests`. Zakres obejmuje podgląd wyniku dla pasm i emisji dopuszczonych przez definicję.
