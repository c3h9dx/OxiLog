# log-storage Specification

## Purpose

Określa, jak użytkownik tworzy i otwiera log oraz jak log jest związany ze swoim backendem (bazą danych), tak żeby dane dało się w przyszłości przenosić między logami i synchronizować.

## Requirements

### Requirement: Tworzenie logu z wyborem backendu
Program SHALL pozwalać utworzyć nowy log i przy jego tworzeniu wymagać wyboru backendu: SQLite albo PostgreSQL. Dla backendu SQLite aplikacja MUST proponować plik `log.oxilog`, a dla PostgreSQL MUST pytać o dane połączenia z bazą.

#### Scenario: Utworzenie logu SQLite
- **WHEN** użytkownik tworzy nowy log i wybiera backend SQLite
- **THEN** program tworzy pusty log w wybranym pliku bazy SQLite i otwiera go do pracy

#### Scenario: Utworzenie logu PostgreSQL
- **GIVEN** pusta baza `sp9abc_dom` na serwerze i konto z prawem tworzenia w niej tabel
- **WHEN** użytkownik tworzy nowy log, wybiera backend PostgreSQL i podaje połączenie z tą bazą
- **THEN** program tworzy w niej pusty log i otwiera go do pracy

#### Scenario: Backend nie jest wybierany domyślnie bez wiedzy użytkownika
- **WHEN** użytkownik tworzy nowy log
- **THEN** program pokazuje wybór backendu, zanim log zostanie utworzony

### Requirement: Backend logu jest stały
Backend wybrany przy tworzeniu logu MUST pozostać przypisany do tego logu na zawsze. Program SHALL NOT oferować zmiany backendu istniejącego logu.

#### Scenario: Brak zmiany backendu
- **WHEN** użytkownik przegląda ustawienia istniejącego logu SQLite
- **THEN** program pokazuje backend logu jako informację, bez możliwości jego zmiany

### Requirement: Otwieranie istniejącego logu
Program SHALL pozwalać otworzyć istniejący log i pracować na jego QSO i Profilach QSO.

#### Scenario: Ponowne otwarcie logu
- **GIVEN** log SQLite z zapisanymi QSO i Profilami QSO
- **WHEN** użytkownik zamyka program i otwiera ten log ponownie
- **THEN** wszystkie QSO i Profile QSO są dostępne w niezmienionej postaci

### Requirement: Globalnie unikalne identyfikatory rekordów
Każde QSO i każdy Profil QSO MUST otrzymać przy utworzeniu identyfikator globalnie unikalny, niezależny od logu i backendu. Identyfikator MUST pozostać niezmienny przez cały czas życia rekordu.

#### Scenario: Identyfikatory nie kolidują między logami
- **GIVEN** dwa niezależnie utworzone logi
- **WHEN** w każdym z nich zostaje zapisane QSO
- **THEN** identyfikatory tych QSO są różne

#### Scenario: Identyfikator nie zmienia się przy edycji
- **WHEN** użytkownik edytuje zapisane QSO
- **THEN** QSO zachowuje swój pierwotny identyfikator

### Requirement: Otwieranie ostatnio używanego logu przy starcie
Przy uruchomieniu program SHALL otworzyć log, z którym ta kopia programu pracowała ostatnio, z pliku albo z bazy PostgreSQL. Jeśli tego logu nie da się otworzyć albo żaden log nie był jeszcze używany, program MUST pokazać ekran wyboru logu z informacją o przyczynie.

#### Scenario: Start z ostatnim logiem
- **GIVEN** ostatnio używany log zawody.oxilog
- **WHEN** użytkownik uruchamia program
- **THEN** program otwiera zawody.oxilog bez dodatkowych pytań

#### Scenario: Ostatni log usunięty z dysku
- **GIVEN** ostatnio używany log, którego plik został usunięty
- **WHEN** użytkownik uruchamia program
- **THEN** program pokazuje ekran wyboru logu z informacją, że ostatniego logu nie znaleziono

#### Scenario: Log wskazany przy uruchomieniu
- **GIVEN** ostatnio używany log zawody.oxilog
- **WHEN** użytkownik uruchamia program z plikiem codzienny.oxilog (np. przez otwarcie pliku z systemu)
- **THEN** program otwiera codzienny.oxilog i zapamiętuje go jako ostatnio używany

#### Scenario: Ostatni log w PostgreSQL
- **GIVEN** ostatnio używany log w bazie `sp9abc_dom`
- **WHEN** użytkownik uruchamia program
- **THEN** program łączy się z tą bazą i otwiera log bez dodatkowych pytań

#### Scenario: Serwer niedostępny przy starcie
- **GIVEN** ostatnio używany log w bazie PostgreSQL, której serwer nie odpowiada
- **WHEN** użytkownik uruchamia program
- **THEN** program pokazuje ekran wyboru logu z przyczyną, a log można otworzyć ponownie bez wpisywania danych połączenia

### Requirement: Wartości pilnowane przez bazę logu
Baza logu SHALL odrzucać wartości spoza list i zakresów ADIF, także zapisywane przez inny program. Dotyczy to pasm, propagacji, kontynentu, DXCC i stref korespondenta oraz własnej stacji, stanów wysłania i odbioru oraz numerów łączności. Baza MUST odrzucać także wartość innego typu niż kolumna. Dokumentacja schematu MUST opisywać te listy i zakresy.

#### Scenario: Wartość spoza listy
- **WHEN** inny program zapisuje w bazie logu QSO z kontynentem XX
- **THEN** baza odrzuca zapis

#### Scenario: Wartość spoza zakresu
- **WHEN** inny program zapisuje w bazie logu Profil QSO ze strefą CQ 41
- **THEN** baza odrzuca zapis

#### Scenario: Tekst w kolumnie liczbowej
- **WHEN** inny program zapisuje w bazie logu QSO z częstotliwością „abc”
- **THEN** baza odrzuca zapis

### Requirement: Brak wartości w bazie logu
Baza logu SHALL przyjmować QSO bez pasma, gdy ma ono częstotliwość, oraz bez propagacji, kontynentu, DXCC, stref i numerów łączności. Brak stanu Club Log MUST znaczyć „do wysłania”. Stany wysłania i odbioru karty QSL, LoTW i eQSL MUST zawsze mieć wartość, w nowym QSO równą N.

#### Scenario: Nieznany kraj i kontynent
- **WHEN** program zapisuje QSO bez DXCC, kontynentu i stref
- **THEN** baza przyjmuje QSO z tymi kolumnami bez wartości

#### Scenario: Stany nowego QSO
- **WHEN** program zapisuje nowe QSO
- **THEN** w bazie stany wysłania i odbioru karty QSL, LoTW i eQSL mają N, a stan Club Log nie ma wartości

### Requirement: Dane połączenia z bazą PostgreSQL
Okno połączenia SHALL mieć pola: serwer, port, baza, użytkownik, hasło i szyfrowanie. Port MUST mieć domyślnie wartość 5432. Serwer, baza i użytkownik MUST być wymagane, a hasło MAY być puste. Hasło MUST być zamaskowane. Okno SHALL wypełniać pola danymi ostatnio używanego połączenia.

#### Scenario: Brak nazwy bazy
- **WHEN** użytkownik wypełnia serwer i użytkownika, a pole bazy zostawia puste
- **THEN** program nie łączy się i wskazuje brakujące pole

#### Scenario: Ponowne użycie danych
- **GIVEN** ostatnio używane połączenie z serwerem db.local i bazą `sp9abc_dom`
- **WHEN** użytkownik otwiera okno połączenia
- **THEN** pola mają te wartości, a hasło jest zamaskowane

### Requirement: Szyfrowanie połączenia z bazą
Użytkownik SHALL wybrać jeden z trybów: szyfrowane ze sprawdzeniem certyfikatu, szyfrowane bez sprawdzenia certyfikatu albo nieszyfrowane. Domyślny MUST być pierwszy. Program MUST NOT sam przechodzić do słabszego trybu, gdy wybrany się nie powiedzie; błąd MUST podawać, że przyczyną jest szyfrowanie.

#### Scenario: Serwer bez szyfrowania
- **GIVEN** serwer, który nie obsługuje szyfrowania
- **WHEN** użytkownik łączy się w trybie domyślnym
- **THEN** połączenie się nie udaje, błąd podaje brak szyfrowania na serwerze, a hasło nie zostaje wysłane

#### Scenario: Własny certyfikat serwera
- **GIVEN** serwer z certyfikatem, któremu system nie ufa
- **WHEN** użytkownik łączy się w trybie bez sprawdzenia certyfikatu
- **THEN** połączenie jest szyfrowane i działa, a w trybie ze sprawdzeniem kończy się błędem certyfikatu

### Requirement: Sprawdzenie połączenia
Okno połączenia SHALL mieć przycisk „Sprawdź połączenie”. Wynik MUST rozróżniać: pustą bazę, bazę z logiem OxiLog, bazę z innymi danymi, log z nowszej wersji programu i błąd połączenia z przyczyną. Sprawdzenie MUST NOT niczego zmieniać w bazie ani zamykać otwartego logu.

#### Scenario: Pusta baza
- **WHEN** użytkownik sprawdza połączenie z pustą bazą
- **THEN** okno informuje, że w bazie można utworzyć log, a baza jest nadal pusta

#### Scenario: Złe hasło
- **WHEN** użytkownik sprawdza połączenie z niepoprawnym hasłem
- **THEN** okno pokazuje, że serwer odrzucił użytkownika albo hasło

### Requirement: Baza przyjmowana jako log
Nowy log SHALL powstać tylko w bazie bez tabel. Gdy baza zawiera log OxiLog, tworzenie MUST zakończyć się błędem z podpowiedzią, żeby ten log otworzyć. Baza z innymi tabelami MUST zostać odrzucona. Otwarcie bazy bez logu MUST zakończyć się błędem. W każdym z tych przypadków baza MUST pozostać bez zmian.

#### Scenario: Tworzenie w bazie z logiem
- **GIVEN** baza z logiem, który ma 100 QSO
- **WHEN** użytkownik próbuje utworzyć w niej nowy log
- **THEN** program podaje, że baza zawiera już log, a 100 QSO zostaje bez zmian

#### Scenario: Obca baza
- **GIVEN** baza z tabelami innego programu
- **WHEN** użytkownik próbuje utworzyć w niej log albo ją otworzyć
- **THEN** program odmawia i nie dodaje żadnej tabeli

#### Scenario: Dwie kopie tworzą log jednocześnie
- **GIVEN** jedna pusta baza
- **WHEN** dwie kopie programu tworzą w niej log w tej samej chwili
- **THEN** powstaje jeden log, a druga kopia dostaje błąd, że baza zawiera już log

### Requirement: Brak uprawnień w bazie PostgreSQL
Gdy konto nie ma prawa do działania w bazie, program SHALL pokazać błąd, który nazywa brak uprawnień, a log MUST pozostać otwarty i bez zmian.

#### Scenario: Konto tylko do odczytu
- **GIVEN** otwarty log i konto z prawem samego odczytu
- **WHEN** użytkownik zapisuje QSO
- **THEN** program pokazuje brak uprawnień, a wpis zostaje w New QSO

### Requirement: Te same funkcje w obu backendach
Wszystkie działania na QSO, Profilach QSO, operatorach, zawodach, potwierdzeniach, imporcie, eksporcie i synchronizacji logów SHALL dawać w logu PostgreSQL takie same wyniki jak w logu SQLite, łącznie z kolejnością list i odrzucaniem niepoprawnych wartości.

#### Scenario: Ten sam plik ADIF
- **GIVEN** pusty log SQLite i pusty log PostgreSQL
- **WHEN** użytkownik importuje do obu ten sam plik ADIF i z obu eksportuje cały log
- **THEN** oba eksporty mają te same QSO w tej samej kolejności i z tymi samymi polami

#### Scenario: Synchronizacja z logiem terenowym
- **GIVEN** log główny w PostgreSQL i log terenowy w SQLite
- **WHEN** użytkownik importuje QSO z logu terenowego
- **THEN** wynik jest taki sam jak przy logu głównym w SQLite

### Requirement: Informacje o logu PostgreSQL
Okno „Informacje o logu” SHALL pokazywać dla logu PostgreSQL serwer, port, bazę i użytkownika zamiast pliku. Hasło MUST NOT być pokazane. Proponowane nazwy plików eksportu MUST zawierać nazwę bazy tam, gdzie dla logu SQLite zawierają nazwę pliku.

#### Scenario: Okno informacji
- **GIVEN** otwarty log w bazie `sp9abc_dom` na db.local:5432
- **WHEN** użytkownik otwiera „Informacje o logu”
- **THEN** okno pokazuje backend PostgreSQL, serwer, port, bazę i użytkownika, bez hasła

### Requirement: Limity czasu bazy PostgreSQL
Nieudane łączenie z serwerem SHALL skończyć się błędem najpóźniej po 5 sekundach. Zapis, edycja albo usunięcie jednego rekordu bez odpowiedzi serwera MUST skończyć się błędem najpóźniej po 10 sekundach. Import i inne działania na wielu rekordach MAY trwać dłużej, dopóki serwer odpowiada. Okna programu MUST działać przez cały ten czas.

#### Scenario: Serwer przestaje odpowiadać
- **GIVEN** otwarty log i serwer, który przestał odpowiadać bez zamknięcia połączenia
- **WHEN** użytkownik zapisuje QSO
- **THEN** najpóźniej po 10 sekundach program pokazuje błąd, a w tym czasie okna reagują na użytkownika

### Requirement: Utrata połączenia z bazą
Po utracie połączenia log SHALL pozostać otwarty z wczytanymi danymi. Nieudane działanie MUST pokazać błąd i zachować wpisane dane. Następne działanie MUST samo nawiązać połączenie, gdy serwer jest znów dostępny.

#### Scenario: Powrót sieci
- **GIVEN** nieudany z braku sieci zapis edycji QSO i nadal otwarte okno edycji
- **WHEN** sieć wraca, a użytkownik zapisuje jeszcze raz
- **THEN** zmiana jest zapisana bez ponownego otwierania logu

### Requirement: Niepewny wynik zapisu QSO
Gdy połączenie zostanie utracone po wysłaniu nowego QSO, a przed odpowiedzią, program SHALL raz ponowić zapis tego samego QSO, co MUST NOT utworzyć drugiego. Gdy ponowienie się nie uda, komunikat MUST podawać, że QSO mogło zostać zapisane i trzeba sprawdzić log przed ponownym zapisem.

#### Scenario: Zgubiona odpowiedź
- **GIVEN** serwer zapisał QSO z DL1ABC, a odpowiedź nie dotarła z powodu zerwanego połączenia
- **WHEN** program ponawia zapis przez nowe połączenie
- **THEN** log ma jedno QSO z DL1ABC, a program pokazuje je jako zapisane

#### Scenario: Ponowienie nieudane
- **GIVEN** połączenie zerwane w trakcie zapisu i serwer nadal niedostępny
- **WHEN** ponowienie się nie udaje
- **THEN** wpis zostaje w New QSO, a komunikat ostrzega, że QSO mogło zostać zapisane

### Requirement: Kilka kopii programu na jednym logu PostgreSQL
Kilka kopii programu SHALL móc jednocześnie pracować na jednym logu PostgreSQL. QSO i profile zapisane przez inną kopię MUST być widoczne najpóźniej po ponownym otwarciu logu. Przy równoczesnej edycji tego samego rekordu MAY obowiązywać ostatni zapis, a proponowane numery łączności w różnych kopiach MAY się powtórzyć.

#### Scenario: QSO z drugiego komputera
- **GIVEN** dwie kopie programu z otwartym tym samym logiem
- **WHEN** pierwsza kopia zapisuje QSO, a w drugiej użytkownik ponownie otwiera log
- **THEN** druga kopia pokazuje to QSO

#### Scenario: Zapisy w tej samej chwili
- **GIVEN** dwie kopie programu z otwartym tym samym logiem
- **WHEN** obie zapisują w tej samej chwili różne QSO
- **THEN** log ma oba QSO
