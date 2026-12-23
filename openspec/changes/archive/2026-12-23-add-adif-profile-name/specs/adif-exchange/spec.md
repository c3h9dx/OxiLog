# Spec Delta

## MODIFIED Requirements

### Requirement: Dopasowanie profilu w trybie Auto
Auto SHALL dopasować osobno dla każdego przyjmowanego QSO profil w otwartym logu według dokładnej zgodności wszystkich 16 pól własnej stacji z wymagania „Nadpisanie danych stacji w pojedynczym QSO”. Gdy rekord ma `APP_OXILOG_PROFILE_NAME`, profil MUST mieć też tę samą nazwę. Brak pola stacji MUST być porównywany jak pusta wartość. Gdy nie ma dopasowania, program MUST utworzyć profil z tym zestawem i używać go ponownie dla tego samego zestawu. Moc i pola dodatkowe nie uczestniczą w porównaniu.

#### Scenario: Brak referencji ma znaczenie
- **GIVEN** istnieje profil z referencją MY_POTA_REF, a w pliku dwa różne QSO bez tej referencji i z pozostałymi 15 polami zgodnymi z profilem
- **WHEN** operator wybiera Auto i nie ma innego dopasowania
- **THEN** powstaje jeden profil z pustą referencją, oba QSO dziedziczą jego dane, a istniejący profil zachowuje swoją referencję

#### Scenario: Zgodny profil mimo różnej mocy
- **GIVEN** profil pasuje we wszystkich 16 polach, a dwa rekordy z pliku mają różne `TX_PWR`
- **WHEN** operator importuje plik w Auto
- **THEN** oba QSO korzystają z istniejącego profilu, a każde ma moc ze swojego rekordu

#### Scenario: Różne własne lokatory graniczne
- **GIVEN** plik ma dwa QSO z tymi samymi danymi stacji, z których tylko jedno ma `MY_VUCC_GRIDS` KN09,KN19
- **WHEN** operator importuje plik w Auto do logu bez profili
- **THEN** powstają dwa profile, a lokatory graniczne KN09,KN19 ma tylko jeden z nich

#### Scenario: Różny inny program
- **GIVEN** plik ma dwa QSO z tymi samymi danymi stacji, z których tylko jedno ma `MY_SIG` WCA i `MY_SIG_INFO` SP-00123
- **WHEN** operator importuje plik w Auto do logu bez profili
- **THEN** powstają dwa profile, a WCA i SP-00123 ma tylko jeden z nich

### Requirement: Nazwa profilu tworzonego w trybie Auto
Profil tworzony przez Auto dla rekordu z `APP_OXILOG_PROFILE_NAME` SHALL dostać tę nazwę. Dla rekordu bez tego pola: profil dla QSO z `CONTEST_ID` SHALL dostać nazwę zawodów z jedynej wczytanej definicji o tym identyfikatorze, bez rozróżniania wielkości liter. Gdy takiej definicji nie ma albo jest ich kilka, nazwą MUST być sam identyfikator. Profil dla QSO bez `CONTEST_ID` MUST dostać nazwę ze znaku stacji i lokatora.

#### Scenario: Zawody ze znaną definicją
- **GIVEN** wczytana definicja „CQ WW DX CW” z identyfikatorem CQ-WW-CW i log bez profili
- **WHEN** użytkownik importuje w Auto QSO z `CONTEST_ID` cq-ww-cw
- **THEN** powstaje profil „CQ WW DX CW” z identyfikatorem CQ-WW-CW

#### Scenario: Zawody bez definicji
- **GIVEN** żadna wczytana definicja nie ma identyfikatora SAC-CW
- **WHEN** użytkownik importuje w Auto QSO z `CONTEST_ID` SAC-CW
- **THEN** powstaje profil „SAC-CW”

#### Scenario: QSO spoza zawodów
- **WHEN** użytkownik importuje w Auto QSO bez `CONTEST_ID`, ze znakiem SP9ABC i lokatorem JO90
- **THEN** nowy profil ma nazwę „SP9ABC JO90”

### Requirement: Wymiana bez utraty danych
Eksport logu, do którego zaimportowano plik ADIF, SHALL zawierać wszystkie pola tego pliku poza `COUNTRY` i `APP_OXILOG_PROFILE_NAME`, z wartościami równymi pierwotnym, z wyjątkiem zapisu częstotliwości, pasma, emisji i czasu, które MUST mieć to samo znaczenie w zapisie kanonicznym ADIF. Czas `TIME_ON` MUST być zapisywany zawsze z sekundami (`HHMMSS`), także gdy w pliku miał postać `HHMM`.

#### Scenario: Import i eksport
- **GIVEN** plik z rekordem zawierającym `NAME` Hans i `COMMENT` tnx QSO
- **WHEN** użytkownik importuje plik do pustego logu i eksportuje cały log
- **THEN** rekord w nowym pliku ma `NAME` Hans i `COMMENT` tnx QSO

#### Scenario: Czas z sekundami w eksporcie
- **GIVEN** plik z rekordem z `TIME_ON` 1830
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku ma `TIME_ON` 183000

## ADDED Requirements

### Requirement: Nazwa Profilu QSO w eksporcie ADIF
Eksport ADIF SHALL zapisywać w każdym rekordzie QSO z profilem pole `APP_OXILOG_PROFILE_NAME` z nazwą tego profilu. QSO bez profilu MUST NOT mieć tego pola. Pole MUST NOT trafiać do wysyłki do LoTW, eQSL ani Club Log.

#### Scenario: Eksport QSO z profilem i bez profilu
- **GIVEN** log z QSO w profilu „Góry Świętokrzyskie” i QSO bez profilu
- **WHEN** użytkownik eksportuje cały log
- **THEN** pierwszy rekord ma `APP_OXILOG_PROFILE_NAME` Góry Świętokrzyskie, a drugi nie ma tego pola

#### Scenario: Wysyłka do serwisu
- **GIVEN** QSO w profilu „Dom” do wysłania do LoTW, eQSL i Club Log
- **WHEN** program przygotowuje dane do wysłania
- **THEN** żaden z rekordów nie zawiera nazwy profilu

### Requirement: Nazwa Profilu QSO w imporcie Auto
Import Auto SHALL odtworzyć profile o nazwach z `APP_OXILOG_PROFILE_NAME`, także gdy mają te same dane stacji. Nazwę MUST porównywać z uwzględnieniem wielkości liter, bez spacji na początku i końcu, a pustą traktować jak brak pola. Nowy profil MUST dostać nazwę z pliku bez zmian, także gdy profil o tej nazwie i innych danych już istnieje. Istniejące profile MUST NOT się zmienić.

#### Scenario: Zawody z dwóch lat
- **GIVEN** plik z QSO z profili „SP DX 2025” i „SP DX 2026” o tych samych danych stacji
- **WHEN** użytkownik importuje plik w Auto do logu bez profili
- **THEN** powstają profile „SP DX 2025” i „SP DX 2026”, a każde QSO jest w swoim profilu

#### Scenario: Istniejący profil o tej samej nazwie i danych
- **GIVEN** log z profilem „Dom” i plik z nowym QSO z nazwą Dom i tymi samymi danymi stacji
- **WHEN** użytkownik importuje plik w Auto
- **THEN** QSO trafia do istniejącego profilu i nie powstaje żaden profil

#### Scenario: Te same dane pod inną nazwą
- **GIVEN** log z profilem „Domyślny” i plik z nowym QSO z nazwą Dom i tymi samymi danymi stacji
- **WHEN** użytkownik importuje plik w Auto
- **THEN** powstaje profil „Dom”, a „Domyślny” się nie zmienia

#### Scenario: Ta sama nazwa i inne dane
- **GIVEN** log z profilem „Dom” z lokatorem JO82 i plik z dwoma nowymi QSO z nazwą Dom i lokatorem JO90
- **WHEN** użytkownik importuje plik w Auto
- **THEN** powstaje jeden profil „Dom” z lokatorem JO90 dla obu QSO, a wcześniejszy ma nadal JO82

#### Scenario: Rekord bez nazwy
- **GIVEN** log z profilem „Dom” i plik z innego programu z nowym QSO o tych samych danych stacji
- **WHEN** użytkownik importuje plik w Auto
- **THEN** QSO trafia do profilu „Dom”

### Requirement: Nazwa profilu z pliku poza trybem Auto
Przy imporcie do wskazanego profilu program SHALL pominąć `APP_OXILOG_PROFILE_NAME`. W żadnym trybie pole MUST NOT zostać polem dodatkowym QSO ani być wymienione w raporcie importu.

#### Scenario: Wskazany profil
- **GIVEN** plik z QSO z nazwą SP DX 2025
- **WHEN** użytkownik importuje go do wskazanego profilu „Dom” i eksportuje log
- **THEN** QSO jest w profilu „Dom”, raport nie wymienia tego pola, a rekord w nowym pliku ma `APP_OXILOG_PROFILE_NAME` Dom
