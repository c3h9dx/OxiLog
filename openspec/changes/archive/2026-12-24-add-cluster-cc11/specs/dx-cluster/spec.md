# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Spoty w formacie CC11
Program SHALL dodawać do tabeli spoty przysłane w formacie CC11, z pełnym komentarzem oraz datą i godziną z linii. Emisję, referencję SOTA i powtórzenia MUST ustalać tak samo jak dla spotów w zwykłym tekście. Oba formaty MUST być czytane przez cały czas połączenia. Linia CC11, której nie da się odczytać, MUST trafić tylko do konsoli.

#### Scenario: Spot z długim komentarzem
- **GIVEN** połączenie z serwerem 24 grudnia 2026 o 12:35 UTC
- **WHEN** serwer przysyła linię `CC11^14062.0^OK1ABC/P^24-Dec-2026^1234Z^CW SOTA OK/KR-001 POTA OK-0012^SP9ABC^503^269^W1NODE^28^15^28^15^^^Czech Republic^Poland^JN89^KN09`
- **THEN** tabela ma spot OK1ABC/P na 14062,0 kHz od SP9ABC z 12:34 UTC, z emisją CW, referencją SOTA OK/KR-001 i komentarzem „CW SOTA OK/KR-001 POTA OK-0012”

#### Scenario: Ten sam spot w dwóch formatach
- **GIVEN** połączenie z dwoma serwerami, z których jeden wysyła zwykły tekst, a drugi CC11
- **WHEN** oba przysyłają ten sam spot, a w CC11 zgłaszający ma postać SP9ABC-2 zamiast SP9ABC
- **THEN** w tabeli jest jeden wiersz z nazwami obu serwerów

#### Scenario: Zmiana formatu w trakcie połączenia
- **GIVEN** serwer wysyłający zwykły tekst
- **WHEN** operator wysyła z konsoli `set/ve7cc`, a serwer przechodzi na CC11
- **THEN** kolejne spoty nadal trafiają do tabeli

#### Scenario: Uszkodzona linia
- **WHEN** serwer przysyła linię `CC11^14062.0^OK1ABC/P`
- **THEN** linia jest w konsoli, a tabela się nie zmienia

### Requirement: Polecenia po zalogowaniu
Karta Cluster SHALL mieć przy każdym serwerze pole „Polecenia po zalogowaniu”. Program MUST wysłać je w podanej kolejności raz po każdym połączeniu, także ponownym, i pokazać w konsoli serwera. Dosłowny zapis `\n` MUST rozdzielać polecenia, a puste polecenia MUST być pomijane. Zmiana pola MUST NOT przerywać połączenia i MUST działać od następnego.

#### Scenario: Dwa polecenia
- **GIVEN** serwer z polem `set/ve7cc\nsh/dx 5`
- **WHEN** program łączy się z nim i loguje
- **THEN** serwer dostaje po znaku osobne linie `set/ve7cc` i `sh/dx 5`, w tej kolejności, a konsola pokazuje oba polecenia

#### Scenario: Ponowne połączenie
- **GIVEN** połączony serwer z niepustym polem poleceń
- **WHEN** połączenie się zrywa, a program łączy się ponownie
- **THEN** serwer dostaje te same polecenia jeszcze raz

#### Scenario: Puste pole
- **GIVEN** serwer z pustym polem poleceń
- **WHEN** program łączy się z nim i loguje
- **THEN** serwer dostaje tylko znak

#### Scenario: Zmiana pola przy połączeniu
- **GIVEN** połączony serwer
- **WHEN** operator zmienia jego polecenia na karcie Cluster
- **THEN** połączenie trwa, a serwer nie dostaje niczego aż do następnego połączenia

### Requirement: Domyślne polecenia po zalogowaniu
Pole „Polecenia po zalogowaniu” SHALL mieć domyślną wartość `set/ve7cc\nsh/dx 5` przy serwerach z listy początkowej, serwerach dodawanych oraz serwerach z ustawień zapisanych przed wprowadzeniem pola. Pole wyczyszczone przez operatora MUST pozostać puste po ponownym uruchomieniu.

#### Scenario: Serwer z wcześniejszych ustawień
- **GIVEN** zapisane ustawienia z serwerem bez pola poleceń
- **WHEN** operator uruchamia program i otwiera kartę Cluster
- **THEN** pole tego serwera ma wartość `set/ve7cc\nsh/dx 5`

#### Scenario: Wyczyszczone pole
- **GIVEN** operator wyczyścił pole poleceń serwera
- **WHEN** uruchamia program ponownie
- **THEN** pole jest puste

### Requirement: Moment wysłania poleceń po zalogowaniu
Program SHALL wysłać polecenia dopiero po znaku logowania, gdy serwer na niego odpowie, a przy braku odpowiedzi po 3 sekundach. Gdy serwer czeka na znak albo hasło, program MUST NOT wysłać poleceń, dopóki to pytanie trwa.

#### Scenario: Pytanie o hasło
- **GIVEN** serwer, który po znaku pyta `password:`
- **WHEN** operator po 10 sekundach wpisuje hasło w konsoli, a serwer odpowiada powitaniem
- **THEN** serwer dostaje polecenia dopiero po powitaniu

#### Scenario: Serwer bez odpowiedzi
- **GIVEN** serwer, który po znaku nic nie przysyła
- **WHEN** mijają 3 sekundy od wysłania znaku
- **THEN** program wysyła polecenia

### Requirement: Format spotów w dymku serwera
Dymek nad nazwą połączonego serwera w oknie Cluster SHALL podawać format spotów: zwykły tekst albo CC11, według ostatniego spotu odebranego w tym połączeniu, także z odpowiedzi `sh/dx`. Przed pierwszym spotem dymek MUST podawać, że format jest jeszcze nieznany. Przy serwerze do spotów dymek MUST nadal wyjaśniać także pogrubienie.

#### Scenario: Przejście na CC11
- **GIVEN** połączony serwer, którego ostatni spot przyszedł w zwykłym tekście
- **WHEN** przychodzi od niego spot CC11
- **THEN** dymek nad nazwą podaje CC11

#### Scenario: Serwer bez CC11
- **GIVEN** serwer, który na `set/ve7cc` odpowiada błędem i przysyła spoty `DX de`
- **WHEN** operator wskazuje jego nazwę kursorem
- **THEN** dymek podaje zwykły tekst

#### Scenario: Nowe połączenie
- **GIVEN** serwer, który przed zerwaniem połączenia wysyłał CC11
- **WHEN** program łączy się z nim ponownie, a żaden spot jeszcze nie przyszedł
- **THEN** dymek podaje, że format jest jeszcze nieznany

#### Scenario: Serwer do spotów
- **GIVEN** pogrubiony serwer wysyłający CC11
- **WHEN** operator wskazuje jego nazwę kursorem
- **THEN** dymek podaje CC11 oraz to, że do tego serwera trafiają spoty operatora

### Requirement: Dymek spotu
Po zatrzymaniu kursora na wierszu tabeli spotów program SHALL pokazać dymek z danymi tego spotu, bez komentarza, niezależnie od formatu i źródła, także z WSJT-X. Brakujące dane MUST być pominięte razem z podpisem. Dymek MUST zawsze opisywać wiersz pod kursorem, mieścić się w oknie i MUST NOT przeszkadzać w kliknięciu, dwukliku, przewijaniu ani menu podręcznym.

#### Scenario: Spot w zwykłym tekście
- **GIVEN** lista krajów DXCC i spot z linii `DX de IU1IMC:    14335.0  IU1PZX/P     SSB 59                         1607Z`
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje IU1PZX/P, 14335,0 kHz, 20M, SSB, datę i godzinę 16:07 UTC, wiek, kraj, kontynent i strefy obu stacji oraz serwer, a nie ma komentarza ani podpisów lokatora i stanu

#### Scenario: Nowy spot pod nieruchomym kursorem
- **GIVEN** dymek otwarty nad pierwszym wierszem tabeli
- **WHEN** przychodzi nowy spot i zajmuje pierwszy wiersz
- **THEN** dymek opisuje nowy spot

#### Scenario: Menu podręczne
- **GIVEN** otwarty dymek spotu
- **WHEN** operator klika wiersz prawym przyciskiem myszy
- **THEN** otwiera się menu tabeli, a dymek znika do jego zamknięcia

### Requirement: Kraj i strefy w dymku spotu
Dymek spotu SHALL podawać kraj, kontynent oraz strefy CQ i ITU stacji DX i zgłaszającego według listy krajów DXCC programu, a gdy jej nie ma, według danych z linii CC11. Stan i lokator stacji MUST pochodzić z danych serwera.

#### Scenario: Brak listy krajów
- **GIVEN** brak listy krajów DXCC i spot CC11 z krajem Czech Republic i strefami ITU 28 i CQ 15
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje Czech Republic oraz strefy ITU 28 i CQ 15

#### Scenario: Lokator zgłaszającego w zwykłym tekście
- **WHEN** serwer przysyła linię `DX de SP9XYZ:    14025.0  DL1ABC       CW up 1                        1234Z JO90`
- **THEN** dymek tego spotu podaje lokator zgłaszającego JO90

### Requirement: Kierunek i odległość w dymku spotu
Gdy znana jest własna pozycja, dymek spotu SHALL podawać azymut krótkiej drogi i odległość do stacji DX: do jej lokatora, a bez niego do środka kraju. Wynik ze środka kraju albo z lokatora wyliczonego przez serwer MUST być oznaczony „≈”. Bez jednej z pozycji dymek MUST pominąć azymut i odległość.

#### Scenario: Lokator w CC11
- **GIVEN** własny lokator KN09 i spot CC11 z lokatorem DX JN89
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje azymut i odległość od KN09 do JN89 bez „≈”

#### Scenario: Zwykły tekst bez lokatora
- **GIVEN** własny lokator KN09, lista krajów DXCC i spot IU1PZX/P bez lokatora
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje azymut i odległość do środka Włoch z „≈”

### Requirement: Oznaczenia wiersza w dymku spotu
Dymek spotu SHALL opisywać słowami oznaczenia, które wiersz ma w tabeli: w trybie Standard nowość kraju, pasma, emisji i szczytu SOTA ze stopniem (brak QSO albo brak potwierdzenia), a w Contest punkty, nowy mnożnik i duplikat. Bez oznaczeń dymek MUST pominąć tę część.

#### Scenario: Nowy kraj
- **GIVEN** tryb Standard, log bez QSO z Japonią i spot JA1ABC z czerwonym znakiem
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje, że kraj jest nowy

### Requirement: Łączenie danych spotu z kilku serwerów
Gdy ten sam spot przychodzi ponownie, program SHALL uzupełnić w istniejącym wierszu brakujące dane. Komentarz MUST zastąpić dłuższym, gdy dotychczasowy jest jego początkiem, i ustalić z niego emisję, referencję SOTA oraz oznaczenia wiersza. Inny komentarz MUST NOT zastąpić dotychczasowego. Kolejność nadejścia MUST NOT zmieniać wyniku uzupełnienia.

#### Scenario: Najpierw zwykły tekst, potem CC11
- **GIVEN** spot OK1ABC/P w zwykłym tekście z komentarzem „QRP portable up 5 SOTA OK/KR-0”, bez referencji SOTA w tabeli
- **WHEN** drugi serwer przysyła ten sam spot w CC11 z komentarzem „QRP portable up 5 SOTA OK/KR-001” i lokatorem JN89
- **THEN** w tabeli jest jeden wiersz z referencją SOTA OK/KR-001 i jej oznaczeniem, z pełnym komentarzem, a dymek podaje lokator JN89

#### Scenario: Najpierw CC11, potem zwykły tekst
- **GIVEN** spot OK1ABC/P w CC11 z pełnym komentarzem i lokatorem JN89
- **WHEN** drugi serwer przysyła ten sam spot w zwykłym tekście ze skróconym komentarzem
- **THEN** wiersz zachowuje pełny komentarz i lokator, a dymek podaje nazwy obu serwerów
