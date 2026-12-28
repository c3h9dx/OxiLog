# Spec Delta

## MODIFIED Requirements

### Requirement: Biblioteka Hamlib dołączona do programu
Program w paczce i w artefakcie z budowania SHALL mieć własną bibliotekę Hamlib, tak że połączenie bezpośrednie działa bez instalowania Hamlib w systemie:
- na macOS paczka `.app`, także jako artefakt budowania;
- na Windows instalator `setup.exe` i archiwum `.zip` z budowania;
- na Linuksie AppImage, także jako artefakt budowania.

Wpis INFO `Hamlib library loaded: <wersja> (<ścieżka>)` MUST podawać ścieżkę biblioteki, którą program faktycznie załadował.

#### Scenario: Windows z instalatora
- **GIVEN** Windows bez zainstalowanej Hamlib i OxiLog zainstalowany z `setup.exe`
- **WHEN** użytkownik wybiera na karcie CAT połączenie bezpośrednie z modelem Dummy i włącza sterowanie radiem
- **THEN** program łączy się z radiem, a Dziennik ma wpis INFO `Hamlib library loaded: Hamlib 4.7.2 (…\libhamlib-4.dll)` ze ścieżką w katalogu programu

#### Scenario: Linux z AppImage
- **GIVEN** Linux z systemową Hamlib 4.3.1 (Ubuntu 22.04) albo bez Hamlib, OxiLog uruchomiony z AppImage
- **WHEN** użytkownik wybiera połączenie bezpośrednie z modelem Dummy i włącza sterowanie radiem
- **THEN** program łączy się z radiem przez Hamlib dołączoną do AppImage, a wpis `Hamlib library loaded` podaje jej ścieżkę wewnątrz AppImage
