# product-identity Specification

## Purpose

Zapewnia jednoznaczną identyfikację programu OxiLog w systemie, interfejsie i danych przekazywanych innym programom.

## Requirements

### Requirement: Nazwa wydania i adres projektu

Nazwa produktu SHALL brzmieć „OxiLog” w obu językach interfejsu i w pakiecie instalacyjnym. Okno „O programie” MUST mieć w pasku tytułu samą nazwę „OxiLog” i wyświetlać nazwę, wersję uruchomionego wydania oraz pełny adres `https://github.com/c3h9dx/OxiLog` jako link, który po kliknięciu otwiera stronę projektu w domyślnej przeglądarce. Gdy przeglądarki nie da się uruchomić, program MUST pokazać błąd na pasku stanu.

#### Scenario: Odczyt adresu projektu

- **WHEN** operator otwiera okno „O programie” w jasnym lub ciemnym motywie
- **THEN** widzi w pasku tytułu „OxiLog”, grafikę dla tego motywu oraz czytelne nazwę OxiLog, wersję i pełny adres, bez obcięcia tekstu

#### Scenario: Kliknięcie adresu projektu

- **WHEN** operator klika adres w oknie „O programie”
- **THEN** domyślna przeglądarka systemu otwiera `https://github.com/c3h9dx/OxiLog`

### Requirement: Uruchamianie wydania deweloperskiego

Polecenie `oxilog` SHALL uruchamiać aplikację. Dane lokalne programu MUST korzystać z katalogu `oxilog`. Przy pierwszym uruchomieniu aplikacja MUST stosować ustawienia początkowe bez importowania ustawień ani ostatniego logu HLog.

#### Scenario: Pierwszy start obok danych HLog

- **GIVEN** na dysku są ustawienia HLog wskazujące ostatni log, a OxiLog nie ma swoich ustawień
- **WHEN** operator uruchamia `oxilog` bez argumentów
- **THEN** widzi wybór logu, a wpis INFO o starcie podaje OxiLog, wersję, własny katalog danych i tryb pracy

### Requirement: Nazwa producenta danych

Eksport ADIF SHALL podawać `OxiLog` w polu PROGRAMID. Nagłówek HTTP User-Agent MUST mieć postać `OxiLog/<wersja>`, a wersja aplikacji w odpowiedzi heartbeat WSJT-X MUST mieć postać `OxiLog <wersja>`.

#### Scenario: Identyfikacja wydania poza aplikacją

- **WHEN** operator eksportuje log, uruchamia pobieranie danych lub łączy instancję WSJT-X
- **THEN** odbiorca odpowiednio odczytuje OxiLog z nagłówka ADIF, żądania HTTP lub informacji o wersji w heartbeat
