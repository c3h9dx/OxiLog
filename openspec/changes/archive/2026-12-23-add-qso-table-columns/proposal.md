# Proposal

## Why

Okna Log i Last QSO pokazują ten sam, stały zestaw 14 kolumn. W Last QSO, które zwykle jest wąską ramką, najważniejsze dane giną wśród kolumn wymagających przewijania w poziomie. W Log nie da się ukryć zbędnych kolumn ani zobaczyć pozostałych danych QSO, np. potwierdzeń, referencji i większości pól Profilu QSO.

## What Changes

- Prawy przycisk myszy na nagłówku tabeli w oknach Log i Last QSO otwiera menu kontekstowe z polami wyboru kolumn.
- Każde z tych okien ma własny wybór, niezależny od drugiego.
- Do wyboru są wszystkie dane QSO, które program obsługuje (58 kolumn), także wszystkie pola Profilu QSO, potwierdzenia, stany wysłania i wymiana w zawodach.
- Last QSO domyślnie pokazuje sześć kolumn: czas UTC, znak, pasmo, emisja, operator i Profil QSO. Dziś pokazuje te same 14 co Log.
- Log domyślnie pokazuje te same 14 kolumn co dziś.
- Last QSO zawsze ma nagłówek tabeli, także przy pustym znaku i przy braku QSO ze stacją.
- Menu ma polecenie przywracające domyślne kolumny danego okna.
- Wybór jest zapamiętany w ustawieniach tej kopii programu.

Założenia:

- Kolejność kolumn jest stała.
- Co najmniej jedna kolumna pozostaje wybrana.
- W trybie Contest obowiązuje ten sam wybór, a cztery kolumny numerów i wymiany są zawsze widoczne na końcu obu tabel, tak jak dziś.

Poza zakresem:

- zmiana kolejności i ręczna zmiana szerokości kolumn,
- pola ADIF, których program nie obsługuje (pola dodatkowe z importu),
- osobny wybór kolumn dla trybu Contest albo dla każdego logu,
- sortowanie w Last QSO i nowe filtry w Log.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `log-view`: wybór kolumn osobno dla okien Log i Last QSO, nowe kolumny, nowe domyślne kolumny i stały nagłówek Last QSO, sortowanie po ukryciu kolumny, zapamiętanie wyboru.

## Impact

- **Rdzeń** (`crates/core`): wiersz listy QSO i jego odczyt obejmują wszystkie pola do wyboru. Log ze 100 000 QSO zajmuje przez to więcej pamięci i może wczytywać się dłużej.
- **Program** (`crates/app`): tabela QSO (`table.rs`), kolumny i sortowanie (`listview.rs`), ustawienia (`settings.rs`), okna Log i Last QSO (`ui.rs`), obsługa komunikatów i Esc (`app.rs`), tłumaczenia pl i en.
- **Plik ustawień:** nowa sekcja z kolumnami; plik bez niej daje kolumny domyślne.
- **Dokumentacja:** `README.md`.
- **Baza, API synchronizacji i zależności:** bez zmian.
