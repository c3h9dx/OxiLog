# Dane własnej stacji w QSO powiązanym z profilem

## Uzasadnienie

Profil opisuje stanowisko, z którego wykonano łączność. Ręczna zmiana jego znaku, lokalizacji lub referencji przy pojedynczym QSO łatwo prowadzi do rozbieżności. Importowane logi mogą jednak celowo zawierać różne stanowiska lub historyczne wartości.

## Zakres zmian

- W New QSO i Edycji QSO pokazywać 13 wskazanych pól własnej stacji tylko do odczytu przy powiązaniu z profilem. Edycja pozostałych danych łączności zachowuje zaimportowane wyjątki.
- WSJT-X dziedziczy chronione pola z profilu. Rozbieżności zgłasza w Dzienniku.
- Import ADIF oferuje Auto (dokładne dopasowanie lub utworzenie profilu dla rekordu) oraz wskazany profil (jawne różnice zapisane w QSO z ostrzeżeniem na konsoli).
- Brak znaku własnej stacji w dowolnym rekordzie odrzuca cały import Auto. Tryb ze wskazaniem profilu umożliwia import tego pliku.

## Funkcje

### Nowe funkcje

### Zmieniane funkcje

- `qso-logging` — ochrona danych stacji przy zapisie ręcznym i obsłudze WSJT-X.
- `adif-exchange` — wybór polityki profili, atomowość tworzenia profili i łączności oraz diagnostyka importu.

## Wpływ

Zmiana obejmuje formularze, obsługę LoggedADIF, usługę importu, transakcję SQLite, raport i testy. Istniejące kolumny nadpisań są nadal potrzebne m.in. dla importu do wskazanego profilu i łączności bez profilu.
