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
Gdy dla trybu Contest w bieżącym trybie okien nie ma zapisanego układu, program SHALL przyjąć kopię bieżącego układu Standard. Gdy ramka New QSO ma w niej domyślną wysokość, program MUST ją powiększyć tak, żeby w domyślnym rozmiarze okna głównego były widoczne przyciski Zapisz, Spot i F1–F8. Okna Ustawień, Edycji QSO, Dziennika, Dyplomów i Łączności dyplomu MUST zachować stan otwarcia przy zmianie trybu pracy.

#### Scenario: Pierwsze wejście w tryb Contest
- **GIVEN** brak zapisanego układu Contest
- **WHEN** operator pierwszy raz przechodzi w tryb Contest
- **THEN** okna pozostają takie jak w trybie Standard, a późniejsze zmiany zapisują się już tylko w układzie Contest

#### Scenario: Miejsce na formularz zawodów
- **GIVEN** brak zapisanego układu Contest, domyślny układ ramek i pasek menu w oknie głównym o domyślnym rozmiarze
- **WHEN** operator pierwszy raz przechodzi w tryb Contest
- **THEN** w ramce New QSO widać bez przewijania przyciski Zapisz, Spot i F1–F8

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

Przewijana lista wewnątrz okna (lista pól Profilu QSO, lista wyników importu, lista operatorów) SHALL zajmować całą szerokość okna albo jego części, w której jest, a jej pionowy pasek przewijania SHALL być przy prawej krawędzi tego obszaru.

#### Scenario: Lista pól Profilu QSO

- **GIVEN** karta Profile QSO w Ustawieniach z listą pól dłuższą niż jej wysokość
- **WHEN** użytkownik ogląda kartę w oknie szerszym niż pola
- **THEN** pasek przewijania listy pól jest przy prawej krawędzi okna, a lista profili po lewej ma własny pasek przy swojej prawej krawędzi, gdy się nie mieści

### Requirement: Kolejność menu programu
Na Windows i Linuksie menu SHALL występować w kolejności: Log, Synchronizacja, Operator, Contest, Dyplomy, QSL, Okno, Ustawienia, Pomoc. Na macOS menu systemowe SHALL mieć kolejność: OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, QSL, Okno, Pomoc. Menu Contest i QSL MUST nazywać się „Contest” i „QSL” w obu językach interfejsu.

#### Scenario: Kolejność menu na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik patrzy na pasek menu okna głównego
- **THEN** menu występują w kolejności Log, Sync, Operator, Contest, Awards, QSL, Window, Settings, Help

#### Scenario: Kolejność menu na macOS
- **GIVEN** program na macOS z interfejsem po polsku
- **WHEN** użytkownik patrzy na menu systemowe
- **THEN** menu występują w kolejności OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, QSL, Okno, Pomoc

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

### Requirement: Okna dialogowe na wierzchu
W trybie wielookienkowym otwarcie okna dialogowego (np. Operator, wybór zawodów, import, raport) SHALL pokazać je na wierzchu i uaktywnić, także gdy okno główne było zasłonięte albo zminimalizowane. Ponowne wywołanie polecenia, którego okno dialogowe jest już otwarte, MUST zrobić to samo i MUST NOT zmieniać jego treści. Kolejne komunikaty programu MUST NOT ponownie uaktywniać okna dialogowego, gdy użytkownik przeszedł do innego okna.

#### Scenario: Wybór zawodów z innego okna
- **GIVEN** tryb wielookienkowy, aktywne okno Log zasłaniające okno główne i Profil QSO, który nie wskazuje zawodów
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno dialogowe z wyborem zawodów jest na wierzchu i aktywne

#### Scenario: Zminimalizowane okno główne
- **GIVEN** tryb wielookienkowy, zminimalizowane okno główne i aktywne okno Mapa
- **WHEN** użytkownik wybiera z menu eksport ADIF
- **THEN** okno dialogowe eksportu ADIF jest widoczne, na wierzchu i aktywne

#### Scenario: Import ADIF po wyborze pliku
- **GIVEN** tryb wielookienkowy i aktywne okno Log
- **WHEN** użytkownik wybiera import ADIF i wskazuje plik w systemowym oknie wyboru
- **THEN** okno dialogowe importu ADIF jest na wierzchu i aktywne

#### Scenario: Ponowne wywołanie
- **GIVEN** otwarty wybór zawodów z zaznaczonymi zawodami, a użytkownik przeszedł do okna Log
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno dialogowe jest znów aktywne, a zaznaczone zawody się nie zmieniają

#### Scenario: Przejście do innego okna
- **GIVEN** otwarte informacje o logu, a użytkownik przeszedł do okna Mapa
- **WHEN** program odbiera nowe spoty i odczyty z radia
- **THEN** okno Mapa pozostaje aktywne

### Requirement: Raport przy aktywnym innym programie
Raport z importu, pobrania, wysyłki albo przeliczenia, który pojawia się w trybie wielookienkowym, gdy aktywny jest inny program, MUST NOT odbierać mu klawiatury. Okno dialogowe z raportem SHALL pokazać się na wierzchu, gdy użytkownik wróci do dowolnego okna OxiLoga, chyba że żadne okno dialogowe nie jest już otwarte.

#### Scenario: Raport w czasie pracy w programie
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywne okno Log
- **WHEN** pobieranie się kończy
- **THEN** okno dialogowe z raportem jest na wierzchu i aktywne

#### Scenario: Raport w czasie pracy w przeglądarce
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywna przeglądarka
- **WHEN** pobieranie się kończy, a użytkownik po chwili klika w okno Mapa
- **THEN** przeglądarka pozostaje aktywna do kliknięcia, a po nim na wierzchu pokazuje się okno dialogowe z raportem

### Requirement: Osobne okno na okna dialogowe
W trybie wielookienkowym okna dialogowe okna głównego SHALL pokazywać się w osobnym oknie systemowym, a nie wewnątrz New QSO. Jego pasek tytułu MUST zawierać tytuł okna dialogowego. Przełączenie trybu okien MUST zachować otwarte okno dialogowe i jego treść. W trybie jednookienkowym okna dialogowe MUST pozostać w oknie głównym.

#### Scenario: Import ADIF przy małym New QSO
- **GIVEN** tryb wielookienkowy i New QSO o rozmiarze 880 × 230 px
- **WHEN** użytkownik wybiera plik do importu ADIF
- **THEN** import ADIF jest osobnym oknem systemowym, w którym widać całą treść i przycisk „Importuj”, a New QSO ma nadal 880 × 230 px

#### Scenario: Przełączenie trybu przy otwartym oknie dialogowym
- **GIVEN** tryb wielookienkowy i okno eksportu ADIF z wybranym zakresem „widoczne”
- **WHEN** użytkownik przełącza program w tryb jednookienkowy
- **THEN** eksport ADIF jest nad ramkami okna głównego z nadal wybranym zakresem „widoczne”, a osobnego okna już nie ma

### Requirement: Blokada New QSO przy oknie dialogowym
Dopóki w trybie wielookienkowym otwarte jest okno dialogowe, New QSO SHALL być przyciemnione i MUST NOT przyjmować myszy ani klawiatury. Kliknięcie w New QSO MUST przenieść okno dialogowe na wierzch i uaktywnić je. Pozostałe okna programu MUST działać jak bez okna dialogowego, poza skrótami zawodów.

#### Scenario: Pisanie w zablokowanym New QSO
- **GIVEN** otwarte informacje o logu, kursor w polu znaku New QSO i wpisany znak DL1ABC
- **WHEN** użytkownik uaktywnia New QSO i naciska litery, Enter oraz Esc
- **THEN** pole nadal zawiera DL1ABC, a program nie zapisuje QSO

#### Scenario: Zasłonięte okno dialogowe
- **GIVEN** okno dialogowe zasłonięte przez okno Log
- **WHEN** użytkownik klika w New QSO
- **THEN** okno dialogowe jest na wierzchu i aktywne

### Requirement: Rozmiar i położenie okna dialogowego
Osobne okno dialogowe SHALL mieć rozmiar dopasowany do treści, także gdy treść się zmieni. Treść wyższa niż ekran MUST dać się przewijać. Okno MUST otwierać się nad New QSO na tym samym ekranie, a zmiana treści MUST NOT przenosić go w inne miejsce, chyba że nie mieści się na ekranie. Położenia i rozmiaru program MUST NOT zapamiętywać.

#### Scenario: Postęp i podsumowanie importu
- **GIVEN** okno importu ADIF przesunięte przez użytkownika
- **WHEN** import przechodzi od wyboru profilu przez postęp do podsumowania
- **THEN** okno zmienia wysokość tak, że widać wszystkie przyciski, i zostaje w miejscu wybranym przez użytkownika

#### Scenario: New QSO na drugim monitorze
- **GIVEN** okno New QSO na drugim monitorze
- **WHEN** użytkownik otwiera informacje o logu
- **THEN** okno dialogowe otwiera się na drugim monitorze

### Requirement: Przyciski paska tytułu okna dialogowego
Przycisk zamknięcia osobnego okna dialogowego SHALL działać jak zamknięcie w jego treści. Gdy okna dialogowego nie można zamknąć, MUST NOT nic robić. Okna MUST NOT dać się zminimalizować. Rozmiar MUST dać się zmieniać tylko w oknie „Problematyczne wpisy”.

#### Scenario: Zamknięcie w trakcie importu
- **GIVEN** trwający import ADIF
- **WHEN** użytkownik naciska przycisk zamknięcia okna
- **THEN** okno pozostaje otwarte, a import trwa

#### Scenario: Zamknięcie wyboru zawodów
- **GIVEN** otwarty wybór zawodów
- **WHEN** użytkownik naciska przycisk zamknięcia okna
- **THEN** wybór jest anulowany jak przyciskiem „Anuluj”, a program działa dalej

#### Scenario: Powiększenie problematycznych wpisów
- **GIVEN** okno „Problematyczne wpisy”
- **WHEN** użytkownik powiększa okno
- **THEN** pole z wpisami rośnie razem z oknem

### Requirement: Kilka okien dialogowych naraz
W trybie wielookienkowym program SHALL pokazywać okna dialogowe w jednym oknie systemowym. Gdy otwartych jest kilka, MUST pokazać najwyższe, a po jego zamknięciu poprzednie z zachowaną treścią. Okno Operator MUST być przed wszystkimi innymi.

#### Scenario: Problematyczne wpisy z podsumowania
- **GIVEN** podsumowanie importu z problematycznymi wpisami
- **WHEN** użytkownik otwiera problematyczne wpisy i zamyka je klawiszem Esc
- **THEN** to samo okno pokazuje najpierw wpisy, a potem znów podsumowanie

### Requirement: Powrót do New QSO po oknie dialogowym
Gdy w trybie wielookienkowym użytkownik zamknie ostatnie otwarte okno dialogowe, które było aktywne, program SHALL uaktywnić New QSO. Zamknięcie okna dialogowego, które nie było aktywne, MUST NOT zmieniać aktywnego okna.

#### Scenario: Wybór operatora i następna łączność
- **GIVEN** tryb wielookienkowy i aktywne okno Operator
- **WHEN** użytkownik zatwierdza operatora i wpisuje DL1ABC
- **THEN** znak DL1ABC jest w polu znaku New QSO

### Requirement: Przewijanie okna dialogowego w oknie głównym
W trybie jednookienkowym okno dialogowe wyższe niż okno główne SHALL dać się przewijać tak, że każdy jego przycisk jest osiągalny.

#### Scenario: Niskie okno główne
- **GIVEN** tryb jednookienkowy i okno główne o wysokości 200 px
- **WHEN** użytkownik otwiera import ADIF i przewija okno dialogowe w dół
- **THEN** widać przycisk „Importuj” i można go nacisnąć

### Requirement: Rozmiar okna głównego przy zmianie ramek
W trybie jednookienkowym upuszczenie, otwarcie i zamknięcie ramki MUST NOT zmieniać rozmiaru okna głównego. Zmiana trybu pracy i otwarcie logu MUST NOT powiększać okna ponad rozmiar zapisany dla danego trybu.

#### Scenario: Upuszczenie ramki obok Mapy
- **GIVEN** tryb jednookienkowy, okno główne 1000 × 700 px i Mapa zajmująca prawą połowę okna
- **WHEN** użytkownik upuszcza ramkę Log na lewej krawędzi Mapy
- **THEN** okno główne ma nadal 1000 × 700 px, a Log jest po lewej stronie Mapy

#### Scenario: Otwarcie Mapy w ciasnym układzie
- **GIVEN** tryb jednookienkowy, okno główne 700 × 400 px z kilkoma ramkami
- **WHEN** użytkownik otwiera Mapę z menu Okno
- **THEN** Mapa pojawia się jako ramka, a okno główne ma nadal 700 × 400 px

#### Scenario: Zmiana trybu pracy
- **GIVEN** tryb jednookienkowy, okno 1400 × 900 px w trybie Standard i zapisany układ Contest z Mapą w oknie 900 × 600 px
- **WHEN** operator przechodzi w tryb Contest
- **THEN** okno główne ma 900 × 600 px

### Requirement: Miejsce dla Mapy po zmianie ramek
Gdy po upuszczeniu, otwarciu albo zamknięciu ramki Mapa jest mniejsza niż jej minimum (`map-view`), program SHALL przesunąć granice ramek tak, żeby je miała. Granice MUST przesunąć się tylko o brakujące miejsce, a inne ramki MUST NOT zejść przez to poniżej 120 px. Gdy to nie wystarcza, Mapa MUST dostać tyle miejsca, ile się da, a układ ramek MUST pozostać taki, jaki wybrał użytkownik.

#### Scenario: Miejsce kosztem sąsiada
- **GIVEN** okno główne 1000 × 700 px i Mapa zajmująca prawą połowę okna
- **WHEN** użytkownik upuszcza ramkę Log na lewej krawędzi Mapy
- **THEN** mapa ma co najmniej 300 × 150 px, a pozostałe ramki co najmniej 120 px szerokości

#### Scenario: Wystarczające miejsce
- **GIVEN** okno główne, w którym Mapa po podziale nadal ma co najmniej 300 × 150 px
- **WHEN** użytkownik upuszcza na jej krawędzi inną ramkę
- **THEN** obie ramki mają po połowie miejsca, a pozostałe granice się nie przesuwają

#### Scenario: Brak miejsca
- **GIVEN** okno główne 520 px szerokości z trzema ramkami obok siebie, w tym Mapą
- **WHEN** użytkownik upuszcza między nimi czwartą ramkę
- **THEN** ramka jest w wybranym miejscu, a mapa ma mniej niż 300 px szerokości

### Requirement: Zawartość menu QSL
Menu QSL SHALL zawierać trzy grupy oddzielone kreskami: własne karty („Drukuj karty…”, „Importuj prośby o karty z Club Log…”), polecenia LoTW i polecenia eQSL. Grupa serwisu SHALL zawierać kolejno wysyłkę oczekujących QSO, pobranie potwierdzeń i ich import z pliku ADIF. „Drukuj karty…” i wszystkie importy MUST być aktywne zawsze przy otwartym logu i tylko wtedy. Menu Log MUST NOT zawierać importu potwierdzeń.

#### Scenario: Układ menu QSL
- **GIVEN** interfejs po polsku
- **WHEN** użytkownik otwiera menu QSL
- **THEN** menu ma kolejno: „Drukuj karty…”, „Importuj prośby o karty z Club Log…”, kreskę, „Wyślij oczekujące do LoTW”, „Pobierz potwierdzenia z LoTW”, „Importuj potwierdzenia LoTW z ADIF…”, kreskę, „Wyślij oczekujące do eQSL”, „Pobierz potwierdzenia z eQSL”, „Importuj potwierdzenia eQSL z ADIF…”

#### Scenario: Import potwierdzeń w menu QSL
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera QSL → Importuj potwierdzenia eQSL z ADIF… i wskazuje plik
- **THEN** program importuje plik jako potwierdzenia eQSL, bez pytania o rodzaj potwierdzeń

#### Scenario: Rezygnacja z wyboru pliku
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera import potwierdzeń LoTW i zamyka okno wyboru pliku bez wskazania pliku
- **THEN** log nie zmienia się, a program nie pokazuje żadnego okna

#### Scenario: Import przy wyłączonym serwisie
- **GIVEN** otwarty log i wyłączony LoTW
- **WHEN** użytkownik otwiera menu QSL
- **THEN** „Importuj potwierdzenia LoTW z ADIF…” jest aktywne

#### Scenario: Menu QSL bez logu
- **GIVEN** włączone LoTW i eQSL i żaden otwarty log
- **WHEN** użytkownik otwiera menu QSL
- **THEN** wszystkie pozycje są widoczne i nieaktywne

#### Scenario: Menu Log bez importu potwierdzeń
- **GIVEN** otwarty log
- **WHEN** użytkownik otwiera menu Log
- **THEN** menu ma polecenia importu i eksportu ADIF, a nie ma importu potwierdzeń LoTW ani eQSL
