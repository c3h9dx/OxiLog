# Spec Delta

## MODIFIED Requirements

### Requirement: Pomijanie duplikatów
Import SHALL pomijać rekord, gdy w logu albo wcześniej w tym samym pliku jest QSO z tym samym znakiem, pasmem, emisją i czasem co do sekundy. Gdy rekord ma `TIME_ON` bez sekund, MUST wystarczyć ta sama data, godzina i minuta; tak samo, gdy sekund nie ma wcześniejszy rekord pliku. Raport importu MUST podawać liczbę pominiętych duplikatów.

#### Scenario: Ponowny import tego samego pliku
- **GIVEN** plik zaimportowany już do logu
- **WHEN** użytkownik importuje ten sam plik ponownie
- **THEN** log nie dostaje nowych QSO, a raport podaje, że wszystkie rekordy są duplikatami

#### Scenario: Dwa bliskie QSO w pliku
- **GIVEN** plik z dwoma rekordami z DL1ABC na 20M w CW, z `TIME_ON` 123000 i 123300
- **WHEN** użytkownik importuje plik do pustego logu
- **THEN** log ma oba QSO, a raport podaje 0 duplikatów

#### Scenario: Bliskie QSO w logu
- **GIVEN** log z QSO z DL1ABC na 20M w CW o 12:30:00
- **WHEN** użytkownik importuje rekord z tym samym znakiem, pasmem i emisją z `TIME_ON` 123001
- **THEN** log ma oba QSO

#### Scenario: Rekord bez sekund
- **GIVEN** log z QSO z DL1ABC na 20M w CW o 18:30:42
- **WHEN** użytkownik importuje dwa rekordy z tym samym znakiem, pasmem i emisją, z `TIME_ON` 1830 i 1831
- **THEN** pierwszy rekord jest duplikatem, a drugi zostaje dodany

#### Scenario: Rekord bez sekund wcześniej w pliku
- **GIVEN** plik z dwoma rekordami z DL1ABC na 20M w CW, najpierw z `TIME_ON` 1830, potem 183042
- **WHEN** użytkownik importuje plik do pustego logu
- **THEN** log ma jedno QSO, a drugi rekord jest duplikatem pierwszego

#### Scenario: Potwierdzenie z innym czasem
- **GIVEN** log z QSO z DL1ABC na 20M w CW o 12:30:00
- **WHEN** użytkownik importuje potwierdzenia eQSL z rekordem tej łączności z `TIME_ON` 1240
- **THEN** QSO dostaje potwierdzenie eQSL, bo reguła duplikatów nie dotyczy importu potwierdzeń

## ADDED Requirements

### Requirement: Lista pominiętych duplikatów
Raport importu SHALL wymieniać pominięte duplikaty: numer rekordu, znak, pasmo, emisję i czas UTC z pliku oraz czas QSO z logu albo numer wcześniejszego rekordu pliku, z którym rekord się powtarza. Raport MAY pokazać tylko pierwsze 500 duplikatów i MUST wtedy podać liczbę pozostałych.

#### Scenario: Duplikat QSO z logu
- **GIVEN** log z QSO z DL1ABC na 20M w CW 2026-12-20 18:30:42
- **WHEN** użytkownik importuje plik, którego rekord 2 to ta sama łączność z `TIME_ON` 1830
- **THEN** raport wymienia rekord 2 z DL1ABC, 20M, CW i czasem z pliku oraz QSO z logu z czasem 2026-12-20 18:30:42

#### Scenario: Duplikat w pliku
- **GIVEN** plik, którego rekord 3 powtarza rekord 1
- **WHEN** użytkownik importuje plik do pustego logu
- **THEN** raport wymienia rekord 3 jako powtórzenie rekordu 1

#### Scenario: Duża liczba duplikatów
- **GIVEN** log z zaimportowanym plikiem z 1200 QSO
- **WHEN** użytkownik importuje ten plik ponownie
- **THEN** raport podaje 1200 duplikatów, wymienia pierwsze 500 i informuje o 700 kolejnych

### Requirement: Podsumowanie importu ADIF w Dzienniku
Udany import pliku ADIF SHALL dodać do Dziennika jeden wpis INFO z trybem importu, liczbą zaimportowanych QSO, pominiętych duplikatów i utworzonych profili. Pojedyncze duplikaty MUST NOT mieć własnych wpisów.

#### Scenario: Import z duplikatami
- **WHEN** import Auto dodaje 2 QSO, pomija 3 duplikaty i tworzy jeden profil
- **THEN** Dziennik ma wpis INFO `ADIF import completed: mode=auto, imported=2, duplicates=3, profiles_created=1` i żadnego wpisu o pojedynczym duplikacie
