# app-log Specification

## Purpose

Zbiera komunikaty programu z bieżącej sesji w dzienniku dostępnym na konsoli i w osobnym oknie, z filtrem poziomu.

## Requirements

### Requirement: Dziennik programu
OxiLog SHALL prowadzić dziennik bieżącej sesji programu. Wpis MUST mieć czas UTC, poziom (DEBUG, INFO, WARN albo ERROR), źródło i treść. Dziennik MUST być przechowywany wyłącznie w pamięci, z limitem liczby wpisów, po którego przekroczeniu najstarsze wpisy są usuwane. Program MUST NOT zapisywać dziennika w żadnym pliku. Do dziennika trafiają tylko wpisy OxiLog, bez komunikatów używanych bibliotek.

#### Scenario: Nowa sesja
- **GIVEN** program działał i dziennik miał wpisy
- **WHEN** operator zamyka program i uruchamia go ponownie
- **THEN** dziennik nie zawiera wpisów z poprzedniej sesji, a na dysku nie powstał plik dziennika

#### Scenario: Przekroczony limit
- **WHEN** liczba wpisów przekracza limit dziennika
- **THEN** najstarsze wpisy znikają, a najnowsze zostają

### Requirement: Wpisy na konsoli
Każdy wpis dodany do dziennika SHALL zostać wypisany na standardowe wyjście błędów z czasem, poziomem, źródłem i treścią.

#### Scenario: Ostrzeżenie na konsoli
- **WHEN** program dodaje do dziennika wpis WARN
- **THEN** ten sam wpis pojawia się na standardowym wyjściu błędów

### Requirement: Komunikaty paska stanu w dzienniku
Każdy komunikat pokazany na pasku stanu SHALL zostać dodany do dziennika: błąd jako ERROR, informacja jako INFO. Pasek stanu MUST nadal pokazywać ostatni komunikat tak jak przed wprowadzeniem dziennika.

#### Scenario: Błąd zapisu
- **WHEN** zapis QSO kończy się błędem
- **THEN** pasek stanu pokazuje błąd jak dotychczas, a dziennik ma wpis ERROR z tą samą treścią

#### Scenario: Kolejny komunikat
- **GIVEN** pasek stanu pokazuje błąd
- **WHEN** pojawia się nowa informacja
- **THEN** pasek stanu pokazuje nową informację, a błąd pozostaje w dzienniku

### Requirement: Poziom DEBUG
Wpisy DEBUG SHALL powstawać tylko wtedy, gdy program uruchomiono z argumentem `--debug`. Argument MUST działać w dowolnym miejscu wywołania. Pierwszy argument niezaczynający się od `--` MUST pozostać ścieżką logu do otwarcia. Odczyty stanu radia MUST NOT dodawać wpisów, także z `--debug`: przy odstępie odczytu 50 ms byłoby ich 20 na sekundę.

#### Scenario: Uruchomienie z --debug
- **WHEN** operator uruchamia `oxilog log.oxilog --debug` przy włączonych callbookach i wpisuje znak w New QSO
- **THEN** program otwiera `log.oxilog`, a sprawdzenie znaku trafia do dziennika i na konsolę jako wpis DEBUG

#### Scenario: Odczyty radia bez wpisów
- **GIVEN** program uruchomiony z `--debug` i połączone radio
- **WHEN** program odczytuje stan radia
- **THEN** dziennik nie dostaje wpisu o odczycie

#### Scenario: Uruchomienie bez --debug
- **WHEN** operator uruchamia program bez `--debug`
- **THEN** dziennik nie zawiera wpisów DEBUG

### Requirement: Okno Dziennik
Program SHALL udostępniać okno „Dziennik” w menu Pomoc. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym, i MUST działać bez otwartego logu. Okno SHALL pokazywać wpisy od najstarszego do najnowszego, dopisywać nowe w trakcie pracy i mieć filtr progu poziomu, który pokazuje wpisy na wybranym poziomie i wyższych. Dostępne progi określa wymaganie „Progi filtra Dziennika”.

#### Scenario: Okno w trybie jednookienkowym
- **GIVEN** program działa w trybie jednookienkowym
- **WHEN** operator wybiera Pomoc → Dziennik
- **THEN** dziennik otwiera się w osobnym oknie systemowym, a nie jako ramka okna głównego

#### Scenario: Filtr progu
- **GIVEN** dziennik ma wpisy INFO, WARN i ERROR
- **WHEN** operator wybiera próg WARN
- **THEN** okno pokazuje tylko wpisy WARN i ERROR

### Requirement: Zmiana źródła DXCC w Dzienniku
Po przełączeniu aktywnego źródła DXCC OxiLog SHALL dodać jeden wpis INFO do Dziennika, widoczny również na konsoli. Wpis MUST podać poprzednie i bieżące źródło, tryb pracy oraz niedostępność wybranej listy, jeśli jej brakuje. Odświeżenie kopii tej samej listy MUST NOT zostać odnotowane jako zmiana źródła.

#### Scenario: Przejście ze Standard do Contest
- **GIVEN** aktywne źródło Big CTY
- **WHEN** OxiLog przechodzi do trybu Contest
- **THEN** Dziennik i konsola pokazują jeden wpis INFO o przełączeniu z Big CTY na CTY

#### Scenario: Odświeżenie kopii bez zmiany trybu
- **GIVEN** tryb Standard z wczytaną listą Big CTY
- **WHEN** w tle pobierane jest nowsze wydanie Big CTY
- **THEN** aktualizacja nie tworzy wpisu o zmianie źródła

### Requirement: Próby pobrania danych w Dzienniku
OxiLog SHALL dodawać wpis INFO z nazwą zbioru przed każdą próbą pobrania CTY, Big CTY, pogody kosmicznej i ekspedycji z ADXO, także przed ponowieniem po błędzie. Nieudana próba MUST dodać wpis WARN z przyczyną i czasem następnej próby. Przy wyłączonym pobieraniu danych z internetu wpisy o próbach MUST NOT powstawać. Wpisy MUST NOT zawierać danych użytkownika.

#### Scenario: Brak sieci
- **GIVEN** brak połączenia z internetem
- **WHEN** program próbuje pobrać CTY
- **THEN** Dziennik ma wpis INFO o próbie i wpis WARN z przyczyną błędu i czasem ponowienia, a kopia CTY pozostaje bez zmian

#### Scenario: Pobieranie wyłączone
- **GIVEN** wyłączone pobieranie danych z internetu
- **WHEN** program działa
- **THEN** Dziennik nie ma wpisów o próbach pobrania

#### Scenario: Nieudane pobranie ekspedycji
- **GIVEN** włączone pobieranie danych z internetu i niedostępny serwer ADXO
- **WHEN** program próbuje pobrać listę ekspedycji
- **THEN** Dziennik ma wpis INFO `Downloading: DXpeditions (ADXO)` i wpis WARN z przyczyną błędu i czasem ponowienia

### Requirement: Aktualizacja danych w Dzienniku
Udane pobranie SHALL dodać wpis INFO o aktualizacji. Dla CTY i Big CTY wpis MUST podać liczbę krajów i zapis kopii lokalnej, a dla Big CTY także identyfikator wydania. Dla pogody kosmicznej wpis MUST podać nowe wartości indeksów K i A oraz SFI z czasami, których dotyczą. Dla ekspedycji z ADXO wpis MUST podać liczbę odczytanych wpisów. Nieudany zapis kopii lokalnej MUST dodać wpis WARN.

#### Scenario: Aktualizacja Big CTY
- **GIVEN** włączone pobieranie danych z internetu i kopia Big CTY starsza niż 7 dni
- **WHEN** program pobiera nowe wydanie Big CTY
- **THEN** Dziennik i konsola pokazują wpis INFO o próbie pobrania Big CTY, a potem wpis INFO z identyfikatorem wydania, liczbą krajów i zapisem kopii

#### Scenario: Nowe wartości pogody kosmicznej
- **WHEN** program pobiera indeksy K i A oraz SFI
- **THEN** Dziennik ma wpis INFO o próbie i wpis INFO z nowymi wartościami, np. `K 1 (2026-12-18T18:00:00Z), A 6 (2026-12-20), SFI 86 (2026-12-17T22:00:00Z)`

#### Scenario: Aktualizacja ekspedycji
- **GIVEN** włączone pobieranie danych z internetu i kopia listy ekspedycji starsza niż 24 godziny
- **WHEN** program pobiera kanał ADXO z 62 czytelnymi wpisami
- **THEN** Dziennik ma wpis INFO `Updated DXpeditions (ADXO): 62 entries; copy saved`

### Requirement: Kopie lokalne przy starcie w Dzienniku
Przy starcie OxiLog SHALL dodać dla każdego zbioru jeden wpis: INFO z datą pobrania wczytanej kopii, INFO o braku kopii albo WARN o kopii nieczytelnej.

#### Scenario: Start z kopią lokalną
- **GIVEN** kopia CTY pobrana 2 dni wcześniej
- **WHEN** operator uruchamia program
- **THEN** Dziennik ma jeden wpis INFO o wczytaniu kopii CTY z datą jej pobrania, bez wpisu o próbie pobrania CTY

### Requirement: Start i zamknięcie programu w Dzienniku
Przy starcie OxiLog SHALL dodać wpis INFO z wersją programu, katalogiem danych i trybem pracy. Przy zamknięciu programu OxiLog SHALL dodać wpis INFO.

#### Scenario: Start programu
- **WHEN** operator uruchamia OxiLog
- **THEN** pierwszy wpis programu w Dzienniku podaje wersję, katalog danych i tryb pracy

### Requirement: Połączenia z serwerami i urządzeniami w Dzienniku
OxiLog SHALL dodawać wpisy o zmianach stanu połączeń z DX Clusterem, radiem przez rigctld i nasłuchu WSJT-X. Łączenie, połączenie i rozłączenie przez operatora MUST być wpisem INFO z nazwą lub adresem i portem. Utrata połączenia, nieudane połączenie i odrzucone polecenie radia MUST być wpisem WARN, a nieudany nasłuch WSJT-X wpisem ERROR z przyczyną. Ponowienia bez zmiany stanu MUST NOT dodawać wpisów.

#### Scenario: Utrata połączenia z clusterem
- **GIVEN** OxiLog jest połączony z serwerem clustera
- **WHEN** serwer zamyka połączenie
- **THEN** Dziennik ma wpis WARN o utracie połączenia z nazwą serwera, a po ponownym połączeniu wpis INFO

#### Scenario: Radio niedostępne
- **GIVEN** włączone sterowanie radiem i rigctld nie działa
- **WHEN** program próbuje się połączyć kilka razy
- **THEN** Dziennik ma jeden wpis WARN o nieudanym połączeniu z adresem i portem, a nie wpis po każdej próbie

#### Scenario: Zajęty port WSJT-X
- **GIVEN** inny program używa portu UDP ustawionego dla WSJT-X
- **WHEN** operator włącza integrację z WSJT-X
- **THEN** Dziennik ma wpis ERROR z numerem portu i przyczyną

### Requirement: Tryb pracy, profil i operator w Dzienniku
OxiLog SHALL dodawać wpis INFO przy zmianie trybu pracy (z nazwą zawodów przy wejściu w Contest), aktywnego Profilu QSO (z nazwą profilu) i operatora sesji (ze znakiem albo informacją o braku operatora). Nieudane przywrócenie sesji zawodów, po którym program wraca do trybu Standard, MUST być wpisem WARN.

#### Scenario: Wejście w zawody
- **WHEN** operator wchodzi w zawody CQ WW CW z profilem „CQ WW”
- **THEN** Dziennik ma wpis INFO o przejściu do trybu Contest z nazwą zawodów i profilu

#### Scenario: Zmiana operatora
- **WHEN** operator wybiera SP9DEF w oknie Operator
- **THEN** Dziennik ma wpis INFO o zmianie operatora sesji na SP9DEF

### Requirement: Nieoczekiwane błędy w Dzienniku
Nieoczekiwany błąd programu (panika wątku) SHALL dodać wpis ERROR z opisem i miejscem błędu, wypisany także na konsolę.

#### Scenario: Panika wątku tła
- **WHEN** wątek tła kończy się nieoczekiwanym błędem
- **THEN** Dziennik i konsola mają wpis ERROR z opisem i miejscem błędu

### Requirement: Karta graficzna w Dzienniku
Po otwarciu okna głównego OxiLog SHALL dodać do Dziennika jeden wpis INFO z interfejsem grafiki, którym rysuje okna, i z nazwą karty graficznej, tak jak podaje je biblioteka rysująca. Wpis MUST powstać raz na uruchomienie programu, także bez otwartego logu, i MUST być widoczny na konsoli. Gdy biblioteka nie poda tych informacji, program SHALL działać dalej bez wpisu. Program MUST NOT zmieniać sposobu rysowania na podstawie tych informacji.

#### Scenario: Karta sprzętowa
- **WHEN** operator uruchamia OxiLog na komputerze z kartą graficzną i program rysuje przez DirectX 12
- **THEN** Dziennik zawiera wpis INFO z interfejsem `Dx12` i nazwą karty, np. `NVIDIA GeForce RTX 3060`

#### Scenario: Rysowanie programowe przez WARP
- **WHEN** operator uruchamia OxiLog w sesji pulpitu zdalnego bez sprzętowej karty graficznej
- **THEN** Dziennik zawiera wpis INFO z interfejsem `Dx12` i nazwą karty `Microsoft Basic Render Driver`
- **AND** program rysuje okna tak samo jak bez tego wpisu

#### Scenario: Rysowanie na procesorze
- **WHEN** operator uruchamia OxiLog ze zmienną `ICED_BACKEND=tiny-skia`
- **THEN** Dziennik zawiera wpis INFO z interfejsem `tiny-skia` i kartą `CPU`

#### Scenario: Jeden wpis na uruchomienie
- **WHEN** operator otwiera i zamyka kolejne okna systemowe albo otwiera inny log
- **THEN** Dziennik nadal zawiera dokładnie jeden wpis o karcie graficznej z bieżącego uruchomienia

#### Scenario: Brak informacji o karcie
- **WHEN** biblioteka rysująca nie poda informacji o karcie
- **THEN** program działa dalej, a Dziennik nie zawiera wpisu o karcie graficznej

### Requirement: Progi filtra Dziennika
Gdy program uruchomiono z argumentem `--debug`, filtr progu w oknie Dziennik SHALL oferować DEBUG, INFO, WARN i ERROR, z domyślnym progiem DEBUG. Bez `--debug` filtr MUST oferować tylko INFO, WARN i ERROR, z domyślnym progiem INFO.

#### Scenario: Filtr bez DEBUG
- **GIVEN** program uruchomiono bez argumentu `--debug`
- **WHEN** operator rozwija filtr progu w oknie Dziennik
- **THEN** lista zawiera INFO, WARN i ERROR, bez DEBUG, a wybrany jest próg INFO

#### Scenario: Filtr z DEBUG
- **GIVEN** program uruchomiono z argumentem `--debug`
- **WHEN** operator rozwija filtr progu w oknie Dziennik
- **THEN** lista zawiera DEBUG, INFO, WARN i ERROR, a wybrany jest próg DEBUG

### Requirement: Język wpisów Dziennika
Wpis, który trafia tylko do Dziennika, SHALL mieć treść po angielsku, taką samą przy każdym języku interfejsu. Treść MUST NOT pochodzić z tłumaczeń interfejsu. Wpis z komunikatem pokazanym także na pasku stanu albo w oknie MUST mieć treść tego komunikatu w języku interfejsu.

#### Scenario: Start programu przy polskim interfejsie
- **GIVEN** wybrany język polski
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis INFO po angielsku z wersją programu, katalogiem danych i trybem pracy, taki sam jak przy interfejsie angielskim

#### Scenario: Utrata połączenia z clusterem
- **GIVEN** wybrany język polski i połączenie z serwerem clustera
- **WHEN** serwer zamyka połączenie
- **THEN** Dziennik ma wpis WARN po angielsku z nazwą serwera

#### Scenario: Błąd zapisu QSO
- **GIVEN** wybrany język polski
- **WHEN** zapis QSO kończy się błędem
- **THEN** pasek stanu pokazuje błąd po polsku, a Dziennik ma wpis ERROR z tą samą polską treścią

### Requirement: Przyczyny błędów we wpisach Dziennika
Przyczyna błędu we wpisie, który trafia tylko do Dziennika (np. nieudane pobranie danych albo nieudane sprawdzenie znaku w callbooku), SHALL być opisana po angielsku. Tekst błędu podany przez serwer albo bibliotekę MAY zostać we wpisie bez zmian.

#### Scenario: Przekroczony czas callbooka
- **GIVEN** wybrany język polski i włączony HamQTH
- **WHEN** zapytanie do HamQTH przekracza limit czasu
- **THEN** Dziennik ma wpis WARN po angielsku z nazwą HamQTH, znakiem i przyczyną po angielsku

### Requirement: Ważność pogody kosmicznej w Dzienniku
Gdy wartość K, A albo SFI traci ważność bez nowszych danych, program SHALL dodać jeden wpis INFO z nazwą pola ADIF i czasem, którego wartość dotyczyła, np. `Space weather K_INDEX expired (period ended 2026-12-18T18:00:00Z)`. Przy zapisie QSO program MUST dodać wpis DEBUG z dopisanymi wartościami pod nazwami pól ADIF albo z nazwami pól pominiętych, bo były nieważne lub ich brakowało. Wpisy MUST NOT zawierać danych innych niż znak korespondenta, czas QSO i wartości pogody kosmicznej.

#### Scenario: Utrata ważności K
- **GIVEN** Kp za okres zakończony o 18:00 UTC i brak nowszych danych
- **WHEN** mija 21:30 UTC
- **THEN** Dziennik ma jeden wpis INFO o utracie ważności `K_INDEX`, także przy kolejnych sprawdzeniach

#### Scenario: Wartości dopisane do QSO
- **GIVEN** ważne K 2,33, A 6 i SFI 145
- **WHEN** operator zapisuje QSO z DL1ABC w New QSO
- **THEN** Dziennik ma wpis DEBUG `Space weather for QSO with DL1ABC 2026-12-21T13:05:00Z: SFI=145, K_INDEX=2, A_INDEX=6`

#### Scenario: Pominięta wartość
- **GIVEN** ważne A i SFI oraz nieważne K
- **WHEN** operator zapisuje QSO z DL1ABC
- **THEN** wpis DEBUG podaje dopisane `SFI` i `A_INDEX` oraz pominięte `K_INDEX`

### Requirement: Pozycja Dziennika w menu
Pozycja „Dziennik” w menu Pomoc SHALL mieć znacznik otwartego okna i MUST być aktywna także bez otwartego logu. Menu Okno MUST NOT zawierać tej pozycji.

#### Scenario: Dziennik bez otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** operator otwiera menu Pomoc
- **THEN** pozycja „Dziennik” jest aktywna, a po otwarciu okna ma znacznik

#### Scenario: Brak Dziennika w menu Okno
- **WHEN** operator otwiera menu Okno
- **THEN** menu nie zawiera pozycji „Dziennik”

### Requirement: Definicje zawodów w Dzienniku
OxiLog SHALL przy każdym wczytaniu definicji zawodów (start programu, przejście ze Standard do Contest i otwarcie okna „Nowe zawody”) dodawać wpis INFO z liczbą poprawnych definicji i ścieżką katalogu osobno dla paczki i katalogu użytkownika: `Contest definitions: 6 from the package (<path>), 2 from the user directory (<path>)`. Gdy pliki użytkownika zastąpiły definicje z paczki, wpis MUST kończyć się ich nazwami: `; replaced: spdxcontest`.

#### Scenario: Definicja zastąpiona przez użytkownika
- **GIVEN** paczka z sześcioma definicjami oraz pliki `spdxcontest.ron` i `sp9-sprint.ron` w katalogu użytkownika
- **WHEN** program startuje
- **THEN** Dziennik ma wpis INFO z liczbami 6 i 2, ścieżkami obu katalogów i zakończeniem `; replaced: spdxcontest`

#### Scenario: Wczytanie po poleceniu „Nowe zawody…”
- **GIVEN** otwarty log
- **WHEN** operator otwiera okno „Nowe zawody”
- **THEN** Dziennik ma nowy wpis INFO z liczbami definicji i ścieżkami obu katalogów

### Requirement: Pominięte definicje zawodów w Dzienniku
Każdy pominięty plik definicji i każdy katalog definicji, którego nie da się odczytać, SHALL dać wpis WARN o tej samej treści, którą program pokazuje w oknie. Brak katalogu MUST NOT dawać wpisu WARN.

#### Scenario: Pominięty plik definicji
- **GIVEN** w katalogu użytkownika jest plik `bad.ron` z błędem składni
- **WHEN** program wczytuje definicje
- **THEN** Dziennik ma wpis WARN z nazwą `bad.ron` i opisem błędu

#### Scenario: Brak katalogu użytkownika
- **GIVEN** program z paczki i brak katalogu `contests` w katalogu danych
- **WHEN** program startuje
- **THEN** wpis INFO podaje 0 definicji z katalogu użytkownika, a wpisu WARN nie ma

### Requirement: Plik ustawień w Dzienniku
Przy starcie OxiLog SHALL dodać jeden wpis z pełną ścieżką pliku ustawień: INFO, gdy odczytał z niego ustawienia, INFO o użyciu ustawień domyślnych, gdy pliku nie ma, albo WARN z przyczyną i użyciem ustawień domyślnych, gdy pliku nie da się odczytać. Przyczyną błędu składni MUST być wiersz i kolumna. Wpis MUST NOT zawierać treści pliku. Gdy system nie podaje katalogu danych, wpis WARN SHALL podać to zamiast ścieżki.

#### Scenario: Zapisane ustawienia
- **GIVEN** poprawny plik `settings.ron` w katalogu danych programu
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik i konsola mają jeden wpis INFO `Settings read from <path>` z pełną ścieżką tego pliku

#### Scenario: Pierwsze uruchomienie
- **GIVEN** brak pliku `settings.ron`
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis INFO `Settings file <path> not found: using default settings`

#### Scenario: Błąd składni
- **GIVEN** plik `settings.ron` z błędem w wierszu 12 i hasłem do serwisu
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis WARN ze ścieżką pliku, wierszem 12 i informacją o ustawieniach domyślnych, a hasła w nim nie ma

#### Scenario: Brak praw do pliku
- **GIVEN** plik `settings.ron`, którego program nie ma prawa czytać
- **WHEN** operator uruchamia OxiLog
- **THEN** Dziennik ma wpis WARN ze ścieżką pliku, przyczyną podaną przez system i informacją o ustawieniach domyślnych

### Requirement: Spoty w Dzienniku
OxiLog SHALL dodawać wpis INFO o każdym spocie przekazanym serwerowi DX Cluster, ze znakiem, częstotliwością i nazwą serwera, oraz wpis ERROR o każdym spocie, którego nie udało się przekazać, z tymi samymi danymi. Wpisy MUST mieć tę samą, przetłumaczoną treść co komunikat na pasku stanu albo w oknie Spot.

#### Scenario: Wysłany spot
- **WHEN** operator wysyła spot OK1ABC/P na 14062,0 kHz do serwera GB7DJK
- **THEN** Dziennik ma jeden wpis INFO ze znakiem, częstotliwością i nazwą serwera, o treści takiej jak na pasku stanu

#### Scenario: Niewysłany spot
- **GIVEN** otwarte okno Spot
- **WHEN** połączenie zrywa się przed przekazaniem spotu
- **THEN** Dziennik ma jeden wpis ERROR o treści takiej jak błąd w oknie i nie ma wpisu INFO o wysłaniu

### Requirement: Polecenia i format spotów clustra w Dzienniku
OxiLog SHALL dodać wpis INFO po wysłaniu poleceń z pola „Polecenia po zalogowaniu”, z nazwą serwera i ich liczbą, np. `Sent 1 login command to cluster GB7DJK (gb7djk.dxcluster.net:7300)`. Wpis MUST NOT zawierać treści poleceń z pola, bo mogą zawierać hasło. Pierwsze rozpoznanie i każda zmiana formatu spotów w połączeniu MUST być wpisem DEBUG z nazwą serwera i formatem: `plain text`, `CC11` albo `JSON`.

#### Scenario: Wysłane polecenia
- **GIVEN** serwer z formatem CC11 i polem `sh/dx 5\nsh/wwv`
- **WHEN** program łączy się z nim i wysyła polecenia
- **THEN** Dziennik ma wpis INFO o żądaniu CC11 oraz jeden wpis INFO z nazwą serwera i liczbą 2, bez tekstu `sh/wwv`

#### Scenario: Puste pole
- **GIVEN** serwer z formatem DX i pustym polem poleceń
- **WHEN** program łączy się z nim
- **THEN** Dziennik nie ma wpisu o żądanym formacie ani o wysłanych poleceniach

#### Scenario: Rozpoznany format
- **GIVEN** Dziennik z wpisami DEBUG
- **WHEN** serwer przysyła trzy spoty JSON z rzędu
- **THEN** Dziennik ma jeden wpis DEBUG o formacie JSON tego serwera

### Requirement: Żądany format spotów w Dzienniku
OxiLog SHALL dodać osobny wpis INFO po wysłaniu serwerowi polecenia włączającego format spotów, z formatem i nazwą serwera, np. `Requested CC11 spots from cluster GB7DJK (gb7djk.dxcluster.net:7300)`.

#### Scenario: Wybrany JSON
- **GIVEN** serwer z formatem JSON
- **WHEN** program łączy się z nim i wysyła polecenie włączające format
- **THEN** Dziennik ma wpis INFO o żądaniu JSON z nazwą serwera

### Requirement: Połączenie z bazą logu w Dzienniku
OxiLog SHALL dodawać po angielsku wpisy z nazwą bazy, serwerem i portem: INFO przy połączeniu, rozłączeniu i odzyskaniu połączenia, WARN przy jego utracie. Kolejne nieudane działania w czasie tej samej przerwy MUST NOT powtarzać wpisu o utracie. Sprawdzenie połączenia MUST dawać wpis DEBUG z wynikiem.

#### Scenario: Otwarcie logu
- **WHEN** użytkownik otwiera log w bazie `sp9abc_dom` na db.local jako op1
- **THEN** Dziennik ma wpis INFO `PostgreSQL: connected to sp9abc_dom at db.local:5432 as op1`

#### Scenario: Przerwa w sieci
- **GIVEN** otwarty log PostgreSQL
- **WHEN** sieć znika, trzy działania się nie udają, a po powrocie sieci czwarte się udaje
- **THEN** Dziennik ma jeden wpis WARN `PostgreSQL: connection to sp9abc_dom at db.local:5432 lost` z przyczyną i jeden wpis INFO `PostgreSQL: connection to sp9abc_dom at db.local:5432 restored`

### Requirement: Błędy bazy logu w Dzienniku
Nieudane otwarcie albo utworzenie logu PostgreSQL oraz nieudany zapis SHALL trafić do Dziennika jako wpis ERROR z tą samą treścią, którą program pokazuje użytkownikowi. Żaden wpis, także na poziomie DEBUG, MUST NOT zawierać hasła do bazy.

#### Scenario: Odrzucone hasło
- **GIVEN** uruchomienie z `--debug`
- **WHEN** użytkownik otwiera log z niepoprawnym hasłem
- **THEN** Dziennik ma wpis ERROR o odrzuconym użytkowniku albo haśle, a wpisane hasło nie występuje w żadnym wpisie
