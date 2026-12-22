# Spec Delta

## Purpose

Określa noty o prawach i teksty licencji dołączane do każdej paczki programu oraz zgodność licencji użytych bibliotek z licencją OxiLog.

## ADDED Requirements

### Requirement: Licencje w paczkach programu

Każda paczka programu dla macOS, Windows i Linuksa SHALL zawierać pełny tekst licencji OxiLog oraz noty o prawach i teksty licencji bibliotek Rusta, biblioteki standardowej Rusta, Hamlib i pozostałych dołączonych bibliotek. Pliki MUST dać się odczytać bez uruchamiania programu i bez internetu. Zbudowanie paczki w GitHub Actions MUST zakończyć się błędem, gdy brakuje któregoś z nich.

#### Scenario: Licencje po pobraniu paczki

- **WHEN** użytkownik otwiera katalog `LICENSES` w `OxiLog.app`, w AppImage albo obok `oxilog.exe`
- **THEN** znajduje tekst GPL v3 oraz noty wszystkich dołączonych bibliotek

#### Scenario: Niepełna paczka

- **WHEN** w paczce budowanej w GitHub Actions brakuje pliku licencji albo ma on inną treść niż w repozytorium
- **THEN** przebieg kończy się błędem z nazwą pliku i nie publikuje artefaktu tego systemu

### Requirement: Zgodność licencji zależności

Noty bibliotek Rusta SHALL obejmować każdy pakiet, który trafia do programu na macOS, Windows lub Linuksie, z nazwą, wersją i tekstem licencji. Pakiet bez własnego tekstu licencji MUST mieć podany adres źródeł, a gdy metadane wskazują autorów, także autorów. CI MUST zgłosić błąd, gdy noty nie odpowiadają bieżącym zależnościom albo gdy zależność nie ma licencji z listy uznanych za zgodne z GPL v3.

#### Scenario: Zmiana wersji zależności

- **WHEN** zmienia się wersja biblioteki, a noty nie zostały odświeżone
- **THEN** CI kończy się błędem i podaje polecenie, które je odświeża

#### Scenario: Zależność z nieuznaną licencją

- **WHEN** do programu trafia biblioteka, której licencji nie ma na liście uznanych
- **THEN** CI kończy się błędem z nazwą biblioteki i jej licencją

#### Scenario: Pakiet bez pliku licencji

- **WHEN** opublikowany pakiet nie zawiera tekstu swojej licencji
- **THEN** noty podają jego nazwę, wersję, adres źródeł, znanych autorów i standardowy tekst zadeklarowanej licencji
