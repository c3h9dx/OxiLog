# Delta specyfikacji

## ADDED Requirements

### Requirement: Spoty z WSJT-X
HLog SHALL wyświetlać w Clusterze nowe dekody odebrane na żywo z rozpoznawalnym znakiem nadającej stacji i znaną częstotliwością. Spot MUST pokazywać czas UTC, znak, częstotliwość sygnału, znaną emisję i treść dekodu. Kolumna Serwer MUST zawierać „WSJT-X”. Spoty SHALL podlegać obowiązującym filtrom pasma i limitom listy.

#### Scenario: Dekod CQ
- **GIVEN** WSJT-X odbiera FT8 przy częstotliwości radia 14 074 kHz
- **WHEN** wysyła nowy dekod „CQ JA1ABC PM95” z przesunięciem 1 250 Hz
- **THEN** Cluster pokazuje JA1ABC na 14 075,250 kHz w FT8 ze źródłem „WSJT-X”

#### Scenario: Dekod rozmowy dwóch stacji
- **WHEN** nowy dekod zawiera „SP9ABC JA1ABC -12”
- **THEN** spot dotyczy nadającej stacji JA1ABC

#### Scenario: Odtworzenie dekodu
- **WHEN** HLog odbiera dekod historyczny albo dekod z odtwarzanego pliku audio
- **THEN** Cluster nie dodaje go jako bieżącego spotu

### Requirement: Widoczność spotów WSJT-X
Obok przełączników serwerów w oknie Cluster program SHALL udostępniać zapamiętywany przełącznik widoczności „WSJT-X”. Ukrycie źródła MUST wyłączyć z tabeli spoty pochodzące wyłącznie z WSJT-X. Wiersz mający widoczne źródło TCP pozostaje dostępny z nazwami widocznych źródeł. Przełącznik dotyczy wyłącznie widoku Cluster.

#### Scenario: Ukrycie spotów przy działającej integracji
- **GIVEN** w tabeli są spoty z WSJT-X i z serwera TCP
- **WHEN** operator wyłącza widoczność „WSJT-X”
- **THEN** znikają wiersze pochodzące tylko z WSJT-X, a odbiór wiadomości UDP, zapis QSO i odsyłanie wyróżnień działają dalej
