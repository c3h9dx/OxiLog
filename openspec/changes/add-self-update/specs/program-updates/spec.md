# Spec Delta

## Purpose

Pozwala operatorowi sprawdzić na żądanie, czy jest nowsza wersja programu OxiLog, i bezpiecznie ją zainstalować bez ręcznej wymiany plików.

## ADDED Requirements

### Requirement: Sprawdzanie tylko na żądanie

Program SHALL sprawdzać dostępność nowej wersji wyłącznie po wybraniu polecenia „Sprawdź aktualizacje…” (po angielsku „Check for updates…”) albo przycisku ponowienia w oknie aktualizacji. Program MUST NOT sprawdzać aktualizacji przy starcie, w tle ani według harmonogramu. Polecenie MUST działać także bez otwartego logu, a przy wyłączonym ustawieniu „Łącz się z internetem” MUST być nieaktywne. Zapytanie MUST NOT zawierać danych użytkownika ani logu.

#### Scenario: Start programu

- **GIVEN** opublikowana wersja nowsza od uruchomionej
- **WHEN** operator uruchamia program i pracuje bez wybierania polecenia
- **THEN** program nie wysyła zapytania o aktualizację i nie pokazuje żadnej informacji o nowej wersji

#### Scenario: Wyłączone łączenie z internetem

- **GIVEN** wyłączone ustawienie „Łącz się z internetem”
- **WHEN** operator otwiera menu Pomoc
- **THEN** polecenie „Sprawdź aktualizacje…” jest nieaktywne

#### Scenario: Bez otwartego logu

- **GIVEN** program bez otwartego logu
- **WHEN** operator wybiera „Sprawdź aktualizacje…”
- **THEN** otwiera się okno aktualizacji i program sprawdza nową wersję

### Requirement: Wynik sprawdzenia

Okno aktualizacji SHALL pokazywać trwające sprawdzanie, a potem jeden z wyników: brak nowszej wersji, dostępna nowsza wersja albo błąd z przyczyną i możliwością ponowienia. Dla nowszej wersji okno MUST pokazać numer uruchomionej i nowej wersji oraz opis zmian. Za nowszą MUST być uznana tylko wersja o wyższym numerze według zasad SemVer. Sprawdzanie MUST NOT blokować pracy z logiem.

#### Scenario: Jest nowsza wersja

- **GIVEN** uruchomiona wersja 0.1.0 i opublikowana wersja 0.2.0
- **WHEN** operator wybiera „Sprawdź aktualizacje…”
- **THEN** okno pokazuje obie wersje, opis zmian wersji 0.2.0 i przycisk „Zaktualizuj i uruchom ponownie”

#### Scenario: Najnowsza wersja

- **GIVEN** uruchomiona wersja równa opublikowanej albo od niej nowsza
- **WHEN** operator sprawdza aktualizacje
- **THEN** okno informuje, że program jest aktualny, i nie proponuje instalacji

#### Scenario: Brak sieci

- **GIVEN** komputer bez połączenia z internetem
- **WHEN** operator sprawdza aktualizacje
- **THEN** okno pokazuje błąd z przyczyną i przycisk ponowienia, a otwarty log działa dalej

### Requirement: Pobranie i sprawdzenie paczki

Program SHALL pobierać paczkę dopiero po wybraniu „Zaktualizuj i uruchom ponownie”, pokazywać postęp i pozwalać na anulowanie do czasu rozpoczęcia instalacji. Przed instalacją program MUST sprawdzić, że paczka jest podpisana kluczem projektu, a podpis dotyczy zapowiedzianej wersji i systemu, na którym działa program. Gdy którykolwiek warunek nie jest spełniony, program MUST NOT zmienić zainstalowanych plików i MUST pokazać błąd.

#### Scenario: Zmieniona paczka

- **GIVEN** paczka, której treść nie zgadza się z podpisem
- **WHEN** operator wybiera „Zaktualizuj i uruchom ponownie”
- **THEN** okno pokazuje błąd podpisu, a zainstalowana wersja działa dalej bez zmian

#### Scenario: Starsza paczka podana jako nowa

- **GIVEN** opis wydania zapowiada wersję 0.3.0, ale wskazuje prawdziwie podpisaną paczkę wersji 0.2.0
- **WHEN** operator wybiera „Zaktualizuj i uruchom ponownie”
- **THEN** program odrzuca paczkę i nie zmienia zainstalowanych plików

#### Scenario: Anulowanie pobierania

- **WHEN** operator anuluje aktualizację w trakcie pobierania
- **THEN** program pozostaje otwarty w dotychczasowej wersji, a późniejszy koniec pobierania nie uruchamia instalacji

### Requirement: Instalacja i ponowne uruchomienie

Po sprawdzeniu paczki program SHALL zapisać dane i zamknąć log tak samo jak przy poleceniu Zakończ, zainstalować nową wersję w miejscu dotychczasowej i ją uruchomić. Ustawienia, logi i pozostałe dane użytkownika MUST pozostać bez zmian.

#### Scenario: Udana aktualizacja

- **GIVEN** uruchomiona wersja 0.1.0 z otwartym logiem i dostępna wersja 0.2.0
- **WHEN** operator wybiera „Zaktualizuj i uruchom ponownie”
- **THEN** program zamyka się, a po chwili uruchamia się wersja 0.2.0 z tymi samymi ustawieniami i logiem

#### Scenario: Windows bez praw administratora

- **GIVEN** program zainstalowany na Windows instalatorem przez zwykłego użytkownika
- **WHEN** operator instaluje aktualizację
- **THEN** instalacja kończy się bez pytania o prawa administratora i uruchamia nową wersję

### Requirement: Ostrzeżenie przed instalacją

Okno z dostępną wersją SHALL uprzedzać, że program zostanie zamknięty, a niedodane QSO w formularzu przepadnie. Na Windows okno MUST też uprzedzać, że zamknięte zostaną inne uruchomione kopie OxiLog.

#### Scenario: Ostrzeżenie na Windows

- **GIVEN** program zainstalowany na Windows instalatorem i dostępna nowsza wersja
- **WHEN** operator ogląda okno aktualizacji przed jej rozpoczęciem
- **THEN** widzi ostrzeżenie o zamknięciu programu, niedodanym QSO i innych uruchomionych kopiach

### Requirement: Nieudana podmiana programu

Gdy podmiana na macOS albo Linuksie się nie uda, program SHALL pozostać otwarty i pokazać błąd z możliwością otwarcia strony wydania.

#### Scenario: Brak miejsca na dysku na Linuksie

- **GIVEN** AppImage na dysku, na którym brakuje miejsca na nową wersję
- **WHEN** operator instaluje aktualizację
- **THEN** program pokazuje błąd, a dotychczasowy plik AppImage jest na swoim miejscu i da się uruchomić

### Requirement: Kopie bez samodzielnej aktualizacji

Program SHALL sam aktualizować się tylko wtedy, gdy działa z `OxiLog.app` na macOS, z AppImage na Linuksie albo z instalacji wykonanej instalatorem `setup.exe` na Windows. W innych przypadkach, a także gdy macOS uruchomił program z tymczasowego położenia, okno MUST pokazać powód i zamiast instalacji dać przycisk otwierający stronę wydania w domyślnej przeglądarce. Gdy przeglądarki nie da się uruchomić, program MUST pokazać błąd na pasku stanu.

#### Scenario: Wersja z archiwum na Windows

- **GIVEN** program uruchomiony z rozpakowanego `.zip` i dostępna nowsza wersja
- **WHEN** operator sprawdza aktualizacje
- **THEN** okno pokazuje nową wersję, wyjaśnia, że ta kopia nie aktualizuje się sama, i ma przycisk otwarcia strony wydania

#### Scenario: Tymczasowe położenie na macOS

- **GIVEN** `OxiLog.app` uruchomiony przez macOS z tymczasowego położenia z powodu kwarantanny
- **WHEN** operator sprawdza aktualizacje i jest nowsza wersja
- **THEN** okno radzi przenieść program do katalogu Aplikacje i nie proponuje instalacji

### Requirement: Publikowane wydania

Każde publiczne wydanie SHALL zawierać paczki dla macOS (Apple Silicon), Linuksa x64 i Windows x64, podpisane kluczem projektu, oraz opis wydania, z którego korzysta program. Numer wersji w programie, paczkach i tagu MUST być ten sam; przy niezgodności wydanie MUST NOT powstać. Wydanie MUST być niewidoczne dla programu, dopóki autor go nie opublikuje.

#### Scenario: Niezgodny numer wersji

- **GIVEN** tag `v0.2.0` i konfiguracja pakowania na Windows z wersją 0.1.0
- **WHEN** CI przygotowuje wydanie
- **THEN** przebieg kończy się błędem, który wskazuje plik z inną wersją, i nie tworzy wydania

#### Scenario: Szkic wydania

- **GIVEN** gotowy szkic wydania 0.2.0, którego autor jeszcze nie opublikował
- **WHEN** operator wersji 0.1.0 sprawdza aktualizacje
- **THEN** program nie proponuje wersji 0.2.0

### Requirement: Aktualizacja w Dzienniku

OxiLog SHALL dodawać do Dziennika wpis INFO z wynikiem sprawdzenia i obiema wersjami, wpis INFO przed instalacją z numerem nowej wersji oraz wpis ERROR z przyczyną, gdy sprawdzenie, pobranie, kontrola podpisu lub instalacja się nie powiedzie. Anulowanie przez operatora MUST być wpisem INFO. Szczegóły techniczne, czyli adres opisu wydania, rozmiar i nazwa paczki, MUST mieć poziom DEBUG.

#### Scenario: Nieudana kontrola podpisu

- **WHEN** pobrana paczka ma niezgodny podpis
- **THEN** Dziennik ma wpis ERROR z numerem wersji i przyczyną odrzucenia

#### Scenario: Przebieg aktualizacji

- **WHEN** operator aktualizuje program z wersji 0.1.0 do 0.2.0
- **THEN** Dziennik ma wpisy INFO o znalezieniu wersji 0.2.0 i o rozpoczęciu jej instalacji
