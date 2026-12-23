# workspace-windows Specification

## Purpose

Określa okna programu, dwa tryby ich wyświetlania (podokna wewnątrz okna głównego albo osobne okna systemowe), przełączanie trybów oraz zapamiętywanie układu okien.

## Requirements

### Requirement: Okna programu
Program SHALL udostępniać okna robocze (New QSO, Log, Last QSO oraz okna dodawane przez kolejne funkcje, na przykład Mapa i Cluster) i okno Ustawień. Każde okno robocze poza oknem głównym oraz okno Ustawień MUST dać się otworzyć i zamknąć z menu programu. Okno Łączności dyplomu MUST NOT mieć pozycji w menu, bo otwiera się z okna Dyplomy.

#### Scenario: Otwarcie zamkniętego okna z menu
- **GIVEN** okno Log jest zamknięte
- **WHEN** użytkownik wybiera Log z menu okien
- **THEN** program pokazuje okno Log

#### Scenario: Łączności dyplomu poza menu
- **GIVEN** otwarte okno Łączności dyplomu
- **WHEN** użytkownik otwiera menu Okno i menu Dyplomy
- **THEN** żadne z nich nie ma pozycji tego okna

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
Okno główne SHALL mieć pasek stanu w obu trybach i na wszystkich systemach. Na Windows i Linuksie okno główne MUST mieć pasek menu programu; na macOS menu programu jest menu systemowym. Zestaw i kolejność menu określa wymaganie „Kolejność menu programu”.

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
Program SHALL zapamiętywać lokalnie, osobno dla każdego trybu okien i trybu pracy (Standard, Contest), które okna robocze są otwarte oraz położenie i rozmiar okna głównego. W trybie jednookienkowym MUST zapamiętywać ułożenie i proporcje ramek, a w wielookienkowym położenie i rozmiar każdego okna. Po zmianie trybu okien lub trybu pracy albo ponownym uruchomieniu program MUST odtworzyć układ zapisany dla bieżących trybów.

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

#### Scenario: Osobne okna trybu Contest
- **GIVEN** tryb Standard z otwartymi oknami Mapa i DXCC oraz zapisany układ Contest z oknami Contest i Band Map
- **WHEN** operator przechodzi w tryb Contest
- **THEN** otwarte są okna Contest i Band Map w zapisanym miejscu, a Mapa i DXCC są zamknięte

#### Scenario: Powrót do trybu Standard
- **GIVEN** tryb Contest, w którym operator zamknął okno Log i przesunął Band Map
- **WHEN** operator wraca do trybu Standard
- **THEN** układ Standard jest taki jak przed wejściem w zawody, z otwartym oknem Log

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

### Requirement: Pierwszy układ trybu Contest
Gdy dla trybu Contest w bieżącym trybie okien nie ma zapisanego układu, program SHALL przyjąć kopię bieżącego układu Standard. Okna Ustawień, Edycji QSO, Dziennika, Dyplomów i Łączności dyplomu MUST zachować stan otwarcia przy zmianie trybu pracy.

#### Scenario: Pierwsze wejście w tryb Contest
- **GIVEN** brak zapisanego układu Contest
- **WHEN** operator pierwszy raz przechodzi w tryb Contest
- **THEN** okna pozostają takie jak w trybie Standard, a późniejsze zmiany zapisują się już tylko w układzie Contest

#### Scenario: Okna niezależne od trybu pracy
- **GIVEN** otwarte okno Dziennik
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno Dziennik pozostaje otwarte

#### Scenario: Dyplomy niezależne od trybu pracy
- **GIVEN** otwarte okno Dyplomy
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno Dyplomy pozostaje otwarte

#### Scenario: Łączności dyplomu niezależne od trybu pracy
- **GIVEN** otwarte okno Łączności dyplomu z podmiotem 1A
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno pozostaje otwarte z tymi samymi filtrami

### Requirement: Pasek przewijania przy krawędzi okna

Gdy zawartość okna albo ramki nie mieści się w pionie, pionowy pasek przewijania SHALL być przy prawej krawędzi okna albo ramki, niezależnie od szerokości zawartości. Przewijany obszar MUST zajmować całą szerokość okna, więc kółko myszy przewija zawartość w każdym miejscu okna. Zawartość MUST NOT być zasłonięta przez pasek.

#### Scenario: Za małe okno New QSO

- **GIVEN** okno New QSO jest szersze niż jego najszerszy wiersz i za niskie na całą zawartość
- **WHEN** użytkownik ogląda okno
- **THEN** pasek przewijania jest przy prawej krawędzi okna, a nie zaraz za przyciskiem „Zapisz”

#### Scenario: Przewijanie kółkiem obok pól

- **GIVEN** okno z przewijaną zawartością węższą niż okno
- **WHEN** użytkownik obraca kółkiem myszy z kursorem po prawej stronie pól, między nimi a krawędzią okna
- **THEN** zawartość okna przewija się

#### Scenario: Pasek nie zasłania pól

- **GIVEN** okno tak wąskie, że zawartość wypełnia całą jego szerokość
- **WHEN** pasek przewijania jest widoczny
- **THEN** pasek nie zasłania pól ani przycisków

### Requirement: Pasek przewijania list w oknie

Przewijana lista wewnątrz okna (lista pól Profilu QSO, lista wyników importu, lista operatorów) SHALL zajmować całą szerokość okna, a jej pionowy pasek przewijania SHALL być przy prawej krawędzi tego obszaru.

#### Scenario: Lista pól Profilu QSO

- **GIVEN** karta Profile QSO w Ustawieniach z listą pól dłuższą niż jej wysokość
- **WHEN** użytkownik ogląda kartę w oknie szerszym niż pola
- **THEN** pasek przewijania listy jest przy prawej krawędzi okna

### Requirement: Kolejność menu programu
Na Windows i Linuksie menu SHALL występować w kolejności: Log, Synchronizacja, Operator, Contest, Dyplomy, Okno, Ustawienia, Pomoc. Na macOS menu systemowe SHALL mieć kolejność: OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, Okno, Pomoc. Menu Contest MUST nazywać się „Contest” w obu językach interfejsu.

#### Scenario: Kolejność menu na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik patrzy na pasek menu okna głównego
- **THEN** menu występują w kolejności Log, Sync, Operator, Contest, Awards, Window, Settings, Help

#### Scenario: Kolejność menu na macOS
- **GIVEN** program na macOS z interfejsem po polsku
- **WHEN** użytkownik patrzy na menu systemowe
- **THEN** menu występują w kolejności OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, Okno, Pomoc

### Requirement: Zawartość menu Pomoc i Okno
Menu Pomoc SHALL zawierać kolejno polecenia „Pomoc” i „Lista zmian”, a po nich „Dziennik”; na Windows i Linuksie przed „Dziennikiem” jest także „O programie OxiLog”, które na macOS pozostaje w menu OxiLog. Menu Okno MUST zawierać okna robocze, tryb okien i wygląd, bez poleceń „Pomoc”, „Lista zmian”, „Dziennik” i „Przełącz tryb Standard / Contest”.

#### Scenario: Menu Pomoc na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik otwiera menu Help
- **THEN** menu zawiera kolejno „Help”, „Changelog”, „About OxiLog” i „Program log”

#### Scenario: Menu Pomoc na macOS
- **GIVEN** program na macOS
- **WHEN** użytkownik otwiera menu Pomoc
- **THEN** menu zawiera kolejno „Pomoc”, „Lista zmian” i „Dziennik”, a „O programie OxiLog” jest w menu OxiLog

### Requirement: Okna dialogowe okna głównego na wierzchu
W trybie wielookienkowym otwarcie okna dialogowego pokazywanego w oknie głównym (Operator, wybór zawodów, informacje o logu, import, eksport, raport) SHALL przenieść okno główne na wierzch i uaktywnić je, także gdy było zasłonięte albo zminimalizowane. Ponowne wywołanie polecenia, którego okno dialogowe jest już otwarte, MUST zrobić to samo i MUST NOT zmieniać jego treści. Kolejne komunikaty programu MUST NOT ponownie uaktywniać okna głównego, gdy użytkownik przeszedł do innego okna.

#### Scenario: Wybór zawodów z innego okna
- **GIVEN** tryb wielookienkowy, aktywne okno Log zasłaniające okno główne i Profil QSO, który nie wskazuje zawodów
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno główne z wyborem zawodów jest na wierzchu i aktywne

#### Scenario: Zminimalizowane okno główne
- **GIVEN** tryb wielookienkowy, zminimalizowane okno główne i aktywne okno Mapa
- **WHEN** użytkownik wybiera z menu eksport ADIF
- **THEN** okno główne wraca na ekran, jest aktywne i pokazuje okno eksportu ADIF

#### Scenario: Import ADIF po wyborze pliku
- **GIVEN** tryb wielookienkowy i aktywne okno Log
- **WHEN** użytkownik wybiera import ADIF i wskazuje plik w systemowym oknie wyboru
- **THEN** okno główne z oknem importu ADIF jest na wierzchu i aktywne

#### Scenario: Ponowne wywołanie
- **GIVEN** otwarty wybór zawodów z zaznaczonymi zawodami, a użytkownik przeszedł do okna Log
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno główne jest znów aktywne, a zaznaczone zawody się nie zmieniają

#### Scenario: Przejście do innego okna
- **GIVEN** otwarte informacje o logu, a użytkownik przeszedł do okna Mapa
- **WHEN** program odbiera nowe spoty i odczyty z radia
- **THEN** okno Mapa pozostaje aktywne

### Requirement: Raport przy aktywnym innym programie
Raport z importu, pobrania, wysyłki albo przeliczenia, który pojawia się w trybie wielookienkowym, gdy aktywny jest inny program, MUST NOT odbierać mu klawiatury. Okno główne z raportem SHALL wyjść na wierzch, gdy użytkownik wróci do dowolnego okna OxiLoga, chyba że żadne okno dialogowe okna głównego nie jest już otwarte.

#### Scenario: Raport w czasie pracy w programie
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywne okno Log
- **WHEN** pobieranie się kończy
- **THEN** okno główne z raportem jest na wierzchu i aktywne

#### Scenario: Raport w czasie pracy w przeglądarce
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywna przeglądarka
- **WHEN** pobieranie się kończy, a użytkownik po chwili klika w okno Mapa
- **THEN** przeglądarka pozostaje aktywna do kliknięcia, a po nim na wierzch wychodzi okno główne z raportem
