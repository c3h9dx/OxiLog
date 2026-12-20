# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Wyłącznik pobierania z internetu`
- TO: `### Requirement: Wyłącznik łączenia z internetem`

## MODIFIED Requirements

### Requirement: Wyłącznik łączenia z internetem
Karta Ogólne w Ustawieniach SHALL mieć ustawienie „Łącz się z internetem”, domyślnie włączone. Gdy jest wyłączone, program MUST NOT łączyć się z żadnym serwerem: ani w celu pobrania danych, ani z serwisami internetowymi. Program MUST wtedy korzystać tylko z lokalnych kopii danych.

#### Scenario: Wyłączenie pobierania
- **GIVEN** włączone łączenie z internetem
- **WHEN** użytkownik wyłącza je na karcie Ogólne
- **THEN** program przestaje pobierać dane i nie łączy się z żadnym serwisem, a okna pokazują ostatnie lokalne kopie

#### Scenario: Ponowne włączenie
- **GIVEN** wyłączone łączenie z internetem i lokalna kopia indeksu K i SFI starsza niż odstęp odświeżania
- **WHEN** użytkownik włącza łączenie z internetem
- **THEN** program pobiera nowe dane bez ponownego uruchamiania

### Requirement: Zapytania bez danych użytkownika
Zapytania pobierające zbiory danych (na przykład indeks K i SFI albo listę krajów DXCC) SHALL NOT zawierać danych użytkownika ani logu: znaku, lokatora, nazwy stanowiska, operatora ani identyfikatorów kopii programu. Połączenia z serwisami, które wymagają danych użytkownika, podlegają zasadom serwisów internetowych i nie są pobieraniem zbiorów danych.

#### Scenario: Treść zapytania
- **GIVEN** aktywny Profil QSO ze znakiem SP9ABC i lokatorem KN09
- **WHEN** program pobiera indeks K i SFI
- **THEN** adres i nagłówki zapytania nie zawierają znaku SP9ABC, lokatora KN09 ani innych danych z logu i Ustawień

## ADDED Requirements

### Requirement: Wpis o wyłączonym łączeniu z internetem
OxiLog SHALL dodać wpis INFO przy wyłączeniu i przy włączeniu ustawienia „Łącz się z internetem” oraz przy starcie programu z wyłączonym ustawieniem.

#### Scenario: Start bez łączenia z internetem
- **GIVEN** wyłączone ustawienie „Łącz się z internetem”
- **WHEN** program startuje
- **THEN** Dziennik ma wpis INFO, że łączenie z internetem jest wyłączone
