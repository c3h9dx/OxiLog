# qsl-requests Specification

## Purpose

Określa import próśb korespondentów o kartę QSL z pliku Club Log OQRS: rozpoznanie pliku, dopasowanie do QSO, dodanie kart do kolejki druku i raport.

## Requirements

### Requirement: Import próśb o karty z pliku Club Log
Polecenie QSL → „Importuj prośby o karty z Club Log…” SHALL wczytać wskazany plik ADIF z prośbami OQRS pobrany ze strony Club Log. Import MUST NOT tworzyć QSO ani zmieniać w QSO pól innych niż stan i droga własnej karty. Import MUST działać bez połączenia z internetem oraz bez włączonego Club Log i jego tokenu.

#### Scenario: Prośba trafia do druku
- **GIVEN** QSO znaku stacji JW/SP9ABC z DL1ABC z kartą „niewysłana” i plik Club Log znaku JW/SP9ABC z prośbą DL1ABC przez biuro o to QSO
- **WHEN** użytkownik importuje plik i otwiera okno „Drukuj karty QSL”
- **THEN** okno pokazuje kartę DL1ABC z drogą „biuro”

#### Scenario: Wyłączony Club Log
- **GIVEN** otwarty log i Club Log wyłączony w Ustawieniach
- **WHEN** użytkownik importuje plik z prośbami
- **THEN** import działa tak samo jak przy włączonym Club Log

### Requirement: Rozpoznanie pliku z prośbami
Program SHALL przyjąć tylko plik, którego nagłówek mówi, że jest to plik próśb o karty z Club Log, i podaje znak stacji. Każdy inny plik, także zwykły eksport logu z Club Log, program MUST odrzucić z podaniem przyczyny, bez zmian w logu.

#### Scenario: Zwykły eksport logu
- **WHEN** użytkownik wskazuje plik ADIF z całym logiem pobranym z Club Log
- **THEN** program informuje, że plik nie zawiera próśb o karty z Club Log, a log się nie zmienia

#### Scenario: Brak znaku stacji
- **WHEN** nagłówek pliku z prośbami nie podaje znaku stacji
- **THEN** program informuje, że nie może odczytać znaku stacji, a log się nie zmienia

### Requirement: Dopasowanie prośby do QSO
Prośba SHALL pasować tylko do QSO, którego efektywny znak stacji jest znakiem z nagłówka pliku. Pozostałe zasady MUST być takie jak przy imporcie potwierdzeń: znak korespondenta, pasmo, grupa emisji i czas ±30 min, z pierwszeństwem dokładnej emisji, a potem najmniejszej różnicy czasu.

#### Scenario: Dwa znaki stacji
- **GIVEN** QSO z DL1ABC na 20M w SSB o 13:37 UTC jako SP9ABC i takie samo QSO jako JW/SP9ABC, oba z kartą „niewysłana”
- **WHEN** użytkownik importuje plik znaku JW/SP9ABC z prośbą DL1ABC o to QSO
- **THEN** kartę „w kolejce do druku” ma tylko QSO znaku JW/SP9ABC

#### Scenario: Inny zapis emisji
- **GIVEN** QSO z DL1ABC na 20M z emisją USB
- **WHEN** plik ma prośbę DL1ABC o to QSO z `MODE` SSB
- **THEN** prośba pasuje do tego QSO

### Requirement: Zmiana własnej karty po prośbie przez biuro
Prośba przez biuro SHALL ustawić kartę „niewysłana” albo „poproszono o kartę” na „w kolejce do druku”. Droga pusta MUST zmienić się na „biuro”, także gdy karta jest już w kolejce, a droga wcześniej ustawiona MUST zostać. Karta „wysłana” i „nie wysyłać” MUST zostać bez żadnych zmian. Import MUST NOT zmieniać potwierdzeń QSO, managera QSL ani stanów wysłania do serwisów.

#### Scenario: Pole QSL_RCVD z pliku
- **GIVEN** jedyne QSO z krajem DXCC, bez potwierdzeń
- **WHEN** użytkownik importuje prośbę o to QSO z `QSL_RCVD` Y i `QSLRDATE` 20261224
- **THEN** karta jest „w kolejce do druku”, a karta od korespondenta jest nadal nieotrzymana i kraj niepotwierdzony

#### Scenario: Wcześniej oznaczona prośba
- **GIVEN** QSO z kartą „poproszono o kartę” bez drogi
- **WHEN** użytkownik importuje prośbę przez biuro o to QSO
- **THEN** karta jest „w kolejce do druku” z drogą „biuro”

#### Scenario: Karta direct
- **GIVEN** QSO z kartą „poproszono o kartę” i drogą „direct”
- **WHEN** użytkownik importuje prośbę przez biuro o to QSO
- **THEN** karta jest „w kolejce do druku” i ma nadal drogę „direct”

#### Scenario: Ponowny import po wydruku
- **GIVEN** karta z poprzedniego importu oznaczona jako „wysłana” z datą 2026-12-25
- **WHEN** użytkownik importuje ten sam plik ponownie
- **THEN** karta jest nadal „wysłana” z datą 2026-12-25

#### Scenario: Stan Club Log
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik importuje prośbę o to QSO
- **THEN** stan Club Log pozostaje „wysłane”

### Requirement: Rekordy inne niż prośba przez biuro
Rekord, który nie jest oczekującą prośbą przez biuro (`QSL_SENT` Q i `QSL_SENT_VIA` B), SHALL zostać pominięty i policzony w raporcie. MUST NOT zmieniać QSO ani być problematycznym wpisem.

#### Scenario: Plik z prośbami direct
- **GIVEN** plik z jedną prośbą przez biuro i jedną z `QSL_SENT_VIA` D, obie o QSO z logu
- **WHEN** użytkownik importuje plik
- **THEN** w kolejce jest tylko karta z prośby przez biuro, a raport podaje 1 pominięty rekord

### Requirement: Raport z importu próśb
Po imporcie program SHALL pokazać znak stacji z pliku oraz liczby: rekordów w pliku, kart dodanych do kolejki, kart z uzupełnioną drogą, próśb bez zmian, rekordów pominiętych i próśb bez pasującego QSO. Prośby bez pasującego QSO MUST być problematycznymi wpisami (`adif-exchange`), w kolejności z pliku.

#### Scenario: Prośba bez QSO
- **GIVEN** plik z prośbą OK1XYZ, z którym nie ma QSO w logu
- **WHEN** użytkownik importuje plik
- **THEN** log się nie zmienia, a raport podaje 1 prośbę bez pasującego QSO i ma przycisk „Pokaż problematyczne (1)”

#### Scenario: Powtórzona prośba
- **GIVEN** plik z dwiema prośbami przez biuro o to samo QSO z kartą „niewysłana”
- **WHEN** użytkownik importuje plik
- **THEN** raport podaje 1 kartę dodaną do kolejki i 1 prośbę bez zmian

### Requirement: Wpisy importu próśb w Dzienniku
Udany import SHALL dodać wpis INFO z liczbą kart dodanych do kolejki, w treści z paska stanu, oraz wpis DEBUG `Club Log OQRS file: station JW/SP9ABC, 3 record(s), 2 queued, 0 route filled, 0 unchanged, 1 skipped, 0 unmatched` z wartościami z importu. Nieudany odczyt, odrzucony plik i błąd zapisu MUST dodać wpis ERROR z przyczyną. Wpisy MUST NOT zawierać adresu e-mail z pliku.

#### Scenario: Udany import
- **GIVEN** uruchomienie z `--debug` i plik z prośbami, w których są adresy e-mail
- **WHEN** użytkownik importuje plik
- **THEN** Dziennik ma wpis INFO i wpis DEBUG ze znakiem stacji i liczbami, a żaden wpis nie zawiera adresu e-mail

#### Scenario: Odrzucony plik
- **WHEN** użytkownik wskazuje plik bez próśb o karty
- **THEN** Dziennik ma wpis ERROR z przyczyną odmowy
