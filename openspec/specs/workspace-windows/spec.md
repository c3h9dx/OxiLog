# workspace-windows Specification

## Purpose

Określa okna programu, dwa tryby ich wyświetlania (podokna wewnątrz okna głównego albo osobne okna systemowe), przełączanie trybów oraz zapamiętywanie układu okien.

## Requirements

### Requirement: Okna programu
Program SHALL udostępniać okna robocze (New QSO, Log, Last QSO oraz okna dodawane przez kolejne funkcje, na przykład Mapa i Cluster) i okno Ustawień. Każde okno poza oknem głównym MUST dać się otworzyć i zamknąć z menu programu.

#### Scenario: Otwarcie zamkniętego okna z menu
- **GIVEN** okno Log jest zamknięte
- **WHEN** użytkownik wybiera Log z menu okien
- **THEN** program pokazuje okno Log

### Requirement: Tryb jednookienkowy
W trybie jednookienkowym wszystkie okna robocze SHALL być ramkami wewnątrz okna głównego, ułożonymi obok siebie tak, że razem wypełniają obszar między menu a paskiem stanu. Ramki MUST NOT nakładać się na siebie. Granice między sąsiednimi ramkami MUST dać się przesuwać myszą.

#### Scenario: Podokna wewnątrz okna głównego
- **GIVEN** tryb jednookienkowy
- **WHEN** użytkownik otwiera okna New QSO i Log
- **THEN** oba okna są widoczne obok siebie wewnątrz okna głównego, żadne nie zasłania drugiego

#### Scenario: Zmiana proporcji ramek
- **GIVEN** tryb jednookienkowy, New QSO nad Logiem
- **WHEN** użytkownik przeciąga granicę między nimi w dół
- **THEN** New QSO staje się wyższe, a Log niższy o tyle samo

#### Scenario: Zamknięcie ramki
- **GIVEN** tryb jednookienkowy, otwarte New QSO, Log i Mapa
- **WHEN** użytkownik zamyka Mapę
- **THEN** Mapa znika, a sąsiednia ramka zajmuje jej miejsce

#### Scenario: Nowe okno robocze jako ramka
- **GIVEN** tryb jednookienkowy, otwarte New QSO i Log
- **WHEN** użytkownik otwiera Cluster z menu Okno
- **THEN** Cluster pojawia się jako ramka obok istniejących, bez nakładania się na nie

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
Okno Ustawień SHALL otwierać się w trybie jednookienkowym jako okno dialogowe nad ramkami okna głównego, a w trybie wielookienkowym jako osobne okno systemowe. Otwarcie okna dialogowego MUST NOT zmieniać układu ramek.

#### Scenario: Ustawienia w trybie jednookienkowym
- **GIVEN** tryb jednookienkowy
- **WHEN** użytkownik otwiera Ustawienia z menu
- **THEN** Ustawienia otwierają się jako okno dialogowe nad ramkami, a po jego zamknięciu ramki są ułożone tak jak przedtem

#### Scenario: Ustawienia w trybie wielookienkowym
- **GIVEN** tryb wielookienkowy
- **WHEN** użytkownik otwiera Ustawienia z menu
- **THEN** Ustawienia otwierają się jako osobne okno systemowe

### Requirement: Zapamiętanie układu okien dla każdego trybu
Program SHALL zapamiętywać lokalnie, osobno dla każdego trybu, które okna są otwarte, a także położenie i rozmiar okna głównego. W trybie jednookienkowym MUST zapamiętywać ułożenie ramek i ich proporcje, a w trybie wielookienkowym położenie i rozmiar każdego okna. Po przełączeniu trybu albo ponownym uruchomieniu program MUST odtworzyć układ zapisany dla bieżącego trybu.

#### Scenario: Odtworzenie układu po ponownym uruchomieniu
- **GIVEN** tryb wielookienkowy, okno Log przeniesione w wybrane miejsce
- **WHEN** użytkownik zamyka program i uruchamia go ponownie
- **THEN** okno Log jest otwarte w tym samym miejscu i z tym samym rozmiarem

#### Scenario: Odtworzenie układu ramek
- **GIVEN** tryb jednookienkowy, Mapa przestawiona na prawo od Logu
- **WHEN** użytkownik zamyka program i uruchamia go ponownie
- **THEN** Mapa jest po prawej stronie Logu, a proporcje ramek są takie jak przed zamknięciem

#### Scenario: Osobne układy obu trybów
- **GIVEN** różne położenia okna Log zapisane w obu trybach
- **WHEN** użytkownik przełącza tryb okien
- **THEN** okno Log pojawia się w położeniu zapisanym dla nowego trybu

### Requirement: Przestawianie ramek
W trybie jednookienkowym użytkownik SHALL móc przeciągnąć ramkę za jej tytuł i upuścić na krawędzi innej ramki. Ramka docelowa MUST podzielić się wtedy na dwie części, a przeciągana ramka MUST zająć część po stronie wskazanej krawędzi. Podczas przeciągania program MUST pokazywać, gdzie ramka zostanie umieszczona.

#### Scenario: Mapa przeniesiona na prawo od Logu
- **GIVEN** tryb jednookienkowy, Mapa pod Logiem
- **WHEN** użytkownik przeciąga Mapę za tytuł i upuszcza ją przy prawej krawędzi Logu
- **THEN** Log i Mapa są obok siebie w poziomie, Mapa po prawej

#### Scenario: Podgląd miejsca upuszczenia
- **GIVEN** tryb jednookienkowy, użytkownik przeciąga ramkę Last QSO
- **WHEN** kursor jest nad dolną częścią ramki Log
- **THEN** program zaznacza dolną połowę Logu jako miejsce, w którym znajdzie się Last QSO

### Requirement: Ponowne otwarcie ramki
W trybie jednookienkowym okno otwarte z menu SHALL pojawić się jako ramka w miejscu, które zajmowało przed zamknięciem, jeśli sąsiednia ramka nadal istnieje. W przeciwnym razie MUST pojawić się przy krawędzi okna głównego, dzieląc miejsce z istniejącymi ramkami.

#### Scenario: Mapa wraca na swoje miejsce
- **GIVEN** tryb jednookienkowy, Mapa po prawej stronie Logu została zamknięta
- **WHEN** użytkownik wybiera Mapa z menu Okno
- **THEN** Mapa pojawia się ponownie po prawej stronie Logu

#### Scenario: Pierwsza ramka po zamknięciu wszystkich
- **GIVEN** tryb jednookienkowy, wszystkie okna robocze zamknięte
- **WHEN** użytkownik wybiera Log z menu Okno
- **THEN** Log wypełnia cały obszar okna głównego
