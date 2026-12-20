# Okno „O programie OxiLog”

## Uzasadnienie

Operator potrzebuje miejsca, w którym może sprawdzić wersję używanego OxiLog, na przykład przy zgłaszaniu problemu. Obecnie macOS udostępnia standardowy panel systemowy, a pasek menu na Windows i Linuksie nie zawiera odpowiedniego polecenia.

## Zakres zmian

- Udostępnić osobne okno „O programie OxiLog” z menu, również przed otwarciem logu.
- Pokazać nazwę OxiLog, wersję uruchomionego programu i grafikę dopasowaną do bieżącego wyglądu.

## Funkcje

### Nowe funkcje

- `about-window` — dostęp do informacji o wydaniu OxiLog i prezentacja grafiki w obu motywach.

### Zmieniane funkcje

## Wpływ

Zmiana obejmuje menu platformowe, obsługę okien i widok iced w `crates/app`, tłumaczenia PL/EN oraz dołączenie istniejących grafik PNG do programu.
