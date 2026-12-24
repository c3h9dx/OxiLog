# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Tabela lokalizacji stacji
Lista lokalizacji stacji TQSL w sekcji LoTW SHALL być tabelą z nagłówkami i jednym wierszem na lokalizację: nazwa, znak, lokator, DXCC, strefy CQ i ITU, IOTA i certyfikat. Puste pole MUST być oznaczone „—”, a brak ważnego certyfikatu z kluczem wyróżniony. Stan i powiat MUST mieć kolumnę tylko wtedy, gdy ma je któraś lokalizacja. W domyślnym rozmiarze okna wszystkie kolumny MUST być widoczne.

#### Scenario: Dwie lokalizacje w tabeli
- **GIVEN** TQSL z lokalizacją „Dom” (SP9ABC, KN09ab, DXCC 269, CQ 15, ITU 28) z ważnym certyfikatem i „Działka” (SP9ABC/P, KO00cd, DXCC 269) bez certyfikatu
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** tabela ma dwa wiersze, strefy i IOTA lokalizacji „Działka” to „—”, tylko ona ma wyróżniony brak certyfikatu, a kolumny stanu i powiatu nie ma

#### Scenario: Lokalizacja ze stanem
- **GIVEN** TQSL z lokalizacją W1AW w stanie CT i lokalizacją SP9ABC
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** tabela ma kolumnę stanu i powiatu z CT dla W1AW i „—” dla SP9ABC

#### Scenario: Długa nazwa
- **GIVEN** lokalizacja z nazwą szerszą niż kolumna
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** nazwa jest w jednej linii i kończy się „…”, a pozostałe kolumny są widoczne
