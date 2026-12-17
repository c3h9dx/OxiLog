# workspace-windows Specification

## Purpose

Określa okna programu, dwa tryby ich wyświetlania (podokna wewnątrz okna głównego albo osobne okna systemowe), przełączanie trybów oraz zapamiętywanie układu okien.

## Requirements

### Requirement: Okna programu
Program SHALL udostępniać okna New QSO, Log i Last QSO oraz okno Ustawień. Każde okno poza oknem głównym MUST dać się otworzyć i zamknąć z menu programu.

#### Scenario: Otwarcie zamkniętego okna z menu
- **GIVEN** okno Log jest zamknięte
- **WHEN** użytkownik wybiera Log z menu okien
- **THEN** program pokazuje okno Log

### Requirement: Tryb jednookienkowy
W trybie jednookienkowym wszystkie okna programu, w tym okno Ustawień, SHALL być podoknami wewnątrz okna głównego. Podokna MUST dać się przesuwać, zmieniać ich rozmiar i nakładać na siebie. Program MUST NOT dokować podokien do krawędzi okna głównego.

#### Scenario: Podokna wewnątrz okna głównego
- **GIVEN** tryb jednookienkowy
- **WHEN** użytkownik otwiera okna New QSO i Log
- **THEN** oba okna są widoczne wewnątrz okna głównego i każde można przesunąć niezależnie

### Requirement: Tryb wielookienkowy
W trybie wielookienkowym każde okno programu SHALL być osobnym oknem systemowym. Oknem głównym MUST być New QSO.

#### Scenario: Okna jako osobne okna systemowe
- **GIVEN** tryb wielookienkowy
- **WHEN** użytkownik otwiera okno Log
- **THEN** Log jest osobnym oknem systemowym, które można przenieść na inny monitor

#### Scenario: Zamknięcie okna głównego
- **GIVEN** tryb wielookienkowy z otwartym oknem Log
- **WHEN** użytkownik zamyka okno New QSO
- **THEN** program kończy pracę tak samo jak po wybraniu polecenia zakończenia

### Requirement: Menu i pasek stanu okna głównego
Okno główne SHALL mieć pasek stanu w obu trybach i na wszystkich systemach. Na Windows i Linuksie okno główne MUST mieć pasek menu programu; na macOS menu programu jest menu systemowym.

#### Scenario: Pasek stanu w trybie wielookienkowym
- **GIVEN** tryb wielookienkowy i otwarty log
- **WHEN** użytkownik patrzy na okno New QSO
- **THEN** okno New QSO ma pasek stanu z backendem logu, aktywnym Profilem QSO, operatorem i liczbą QSO

### Requirement: Przełączanie trybu okien
Program SHALL pozwalać przełączyć tryb okien z menu w czasie pracy, bez ponownego uruchamiania. Przełączenie MUST zachować otwarte okna i ich niezapisaną zawartość.

#### Scenario: Przełączenie zachowuje wpisane dane
- **GIVEN** tryb jednookienkowy, w New QSO wpisany znak DL1ABC
- **WHEN** użytkownik przełącza program w tryb wielookienkowy
- **THEN** New QSO jest oknem głównym i nadal zawiera znak DL1ABC

### Requirement: Okno Ustawień zgodne z trybem okien
Okno Ustawień SHALL otwierać się tak jak pozostałe okna bieżącego trybu: w trybie jednookienkowym jako podokno okna głównego, w trybie wielookienkowym jako osobne okno systemowe.

#### Scenario: Ustawienia w trybie jednookienkowym
- **GIVEN** tryb jednookienkowy
- **WHEN** użytkownik otwiera Ustawienia z menu
- **THEN** Ustawienia otwierają się jako podokno wewnątrz okna głównego

#### Scenario: Ustawienia w trybie wielookienkowym
- **GIVEN** tryb wielookienkowy
- **WHEN** użytkownik otwiera Ustawienia z menu
- **THEN** Ustawienia otwierają się jako osobne okno systemowe

### Requirement: Zapamiętanie układu okien dla każdego trybu
Program SHALL zapamiętywać lokalnie, osobno dla każdego trybu, które okna są otwarte oraz ich położenie i rozmiar, a także położenie i rozmiar okna głównego. Po przełączeniu trybu albo ponownym uruchomieniu program MUST odtworzyć układ zapisany dla bieżącego trybu.

#### Scenario: Odtworzenie układu po ponownym uruchomieniu
- **GIVEN** tryb wielookienkowy, okno Log przeniesione w wybrane miejsce
- **WHEN** użytkownik zamyka program i uruchamia go ponownie
- **THEN** okno Log jest otwarte w tym samym miejscu i z tym samym rozmiarem

#### Scenario: Osobne układy obu trybów
- **GIVEN** różne położenia okna Log zapisane w obu trybach
- **WHEN** użytkownik przełącza tryb okien
- **THEN** okno Log pojawia się w położeniu zapisanym dla nowego trybu
