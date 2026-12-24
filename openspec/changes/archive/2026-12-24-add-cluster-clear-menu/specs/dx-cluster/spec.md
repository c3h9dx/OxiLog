# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Menu podręczne tabeli spotów
Naciśnięcie prawego przycisku myszy na tabeli spotów poza jej nagłówkiem, także na pustej tabeli, SHALL otwierać przy kursorze menu z poleceniem „Wyczyść wszystkie spoty”. Nagłówek tabeli MUST NOT otwierać menu. Menu MUST mieścić się w obszarze tabeli. Prawy przycisk MUST NOT zmieniać zaznaczenia spotu ani New QSO, ani przestrajać radia. Gdy program nie ma żadnego spotu, polecenie MUST być nieaktywne.

#### Scenario: Otwarcie menu na spocie
- **GIVEN** połączone radio, zaznaczony spot DL1ABC i spot OK1XYZ w tabeli
- **WHEN** operator naciska prawy przycisk na wierszu OK1XYZ
- **THEN** przy kursorze pojawia się menu z aktywnym poleceniem „Wyczyść wszystkie spoty”, zaznaczony zostaje DL1ABC, a radio i New QSO się nie zmieniają

#### Scenario: Nagłówek tabeli
- **WHEN** operator naciska prawy przycisk na nagłówku kolumny „Zgłaszający”
- **THEN** menu się nie otwiera

#### Scenario: Menu przy krawędzi tabeli
- **WHEN** operator naciska prawy przycisk w prawym dolnym rogu tabeli
- **THEN** całe menu jest widoczne

#### Scenario: Wszystkie spoty ukryte filtrem
- **GIVEN** spoty tylko na 40M i filtr pasm ustawiony na 20M, więc tabela jest pusta
- **WHEN** operator naciska prawy przycisk w miejscu tabeli
- **THEN** polecenie „Wyczyść wszystkie spoty” jest aktywne

#### Scenario: Brak spotów
- **GIVEN** program nie ma żadnego spotu
- **WHEN** operator otwiera menu
- **THEN** polecenie „Wyczyść wszystkie spoty” jest nieaktywne

### Requirement: Zamykanie menu tabeli spotów
Menu SHALL zamykać się po wybraniu polecenia, po kliknięciu poza nim w tabeli spotów i po naciśnięciu Esc w oknie, w którym jest Cluster. Zamknięcie bez wyboru polecenia MUST NOT usuwać spotów, zmieniać zaznaczenia ani New QSO.

#### Scenario: Kliknięcie obok menu
- **GIVEN** otwarte menu tabeli spotów
- **WHEN** operator klika inny wiersz tabeli
- **THEN** menu się zamyka, a spoty i zaznaczenie się nie zmieniają

#### Scenario: Esc przy wpisanym znaku
- **GIVEN** tryb jednookienkowy, znak DL1ABC w New QSO i otwarte menu tabeli spotów
- **WHEN** operator naciska Esc
- **THEN** menu się zamyka, a znak DL1ABC zostaje w New QSO

### Requirement: Czyszczenie wszystkich spotów
Polecenie „Wyczyść wszystkie spoty” SHALL usuwać z programu wszystkie spoty, które ma on w chwili wyboru, ze wszystkich pasm i źródeł, także ukryte filtrem lub granicami pasm. Spoty MUST zniknąć również z Band Mapy i z wyróżnień okna DX-pedition. Połączenia z serwerami, filtry i konsola MUST pozostać bez zmian.

#### Scenario: Czyszczenie przy włączonym filtrze
- **GIVEN** spoty na 20M i 40M, spot z WSJT-X i filtr pasm ustawiony na 20M
- **WHEN** operator wybiera „Wyczyść wszystkie spoty”, a potem ustawia filtr na wszystkie pasma
- **THEN** tabela jest pusta, a filtr pasm i połączenia z serwerami działają jak przedtem

#### Scenario: Inne okna po czyszczeniu
- **GIVEN** spot 5X7W na skali Band Mapy i ekspedycja 5X7W wyróżniona w oknie DX-pedition
- **WHEN** operator wybiera „Wyczyść wszystkie spoty”
- **THEN** 5X7W znika ze skali, a ekspedycja traci wyróżnienie spotu

### Requirement: Spoty po czyszczeniu
Spoty odebrane po czyszczeniu SHALL trafiać na listę tak jak na początku pracy programu. Spot usunięty czyszczeniem i przysłany ponownie MUST wrócić na listę, jeśli nie jest starszy niż 60 minut. Tabela MUST pokazywać nowe spoty od góry, niezależnie od przewinięcia sprzed czyszczenia.

#### Scenario: Odtworzenie listy przez sh/dx
- **GIVEN** spot DL1ABC sprzed 10 minut usunięty poleceniem „Wyczyść wszystkie spoty”
- **WHEN** odpowiedź na `sh/dx` przynosi ten sam spot
- **THEN** DL1ABC jest w tabeli z wiekiem „10 min”

#### Scenario: Przewinięta lista
- **GIVEN** lista 200 spotów przewinięta na sam dół
- **WHEN** operator wybiera „Wyczyść wszystkie spoty”, a potem cluster przysyła 100 spotów
- **THEN** tabela pokazuje od góry najnowsze spoty, bez pustego miejsca
