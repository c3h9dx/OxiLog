# online-services Specification

## Purpose

Określa wspólne zasady połączeń z serwisami internetowymi, które wymagają danych użytkownika: wysyłki QSO, pobierania potwierdzeń i sprawdzania znaków w callbookach. Obejmuje włączanie serwisów, przechowywanie danych logowania, bezpieczeństwo połączeń, obsługę błędów i wpisy w Dzienniku programu.

## Requirements

### Requirement: Serwis włączany osobno
Każdy serwis SHALL mieć w Ustawieniach własny przełącznik, domyślnie wyłączony. Gdy serwis jest wyłączony, program MUST NOT łączyć się z nim ani wysyłać do niego żadnych danych, także na polecenie użytkownika. Wyłączenie serwisu MUST zachować jego dane logowania.

#### Scenario: Nowa instalacja
- **WHEN** użytkownik uruchamia program po raz pierwszy
- **THEN** żaden serwis nie jest włączony i program nie łączy się z żadnym serwisem

#### Scenario: Wyłączenie serwisu z wpisanym hasłem
- **GIVEN** włączony serwis z wpisanym loginem i hasłem
- **WHEN** użytkownik wyłącza serwis i włącza go ponownie
- **THEN** login i hasło są nadal wpisane, a w czasie, gdy serwis był wyłączony, program nie łączył się z nim

### Requirement: Serwisy a wyłącznik łączenia z internetem
Gdy ustawienie „Łącz się z internetem” jest wyłączone, program MUST NOT łączyć się z żadnym serwisem, także włączonym. Polecenie serwisu wydane wtedy przez użytkownika SHALL zakończyć się bez połączenia, z komunikatem, że łączenie z internetem jest wyłączone.

#### Scenario: Polecenie przy wyłączonym internecie
- **GIVEN** włączony serwis i wyłączone ustawienie „Łącz się z internetem”
- **WHEN** użytkownik wydaje polecenie tego serwisu
- **THEN** program nie łączy się z serwisem i pokazuje na pasku stanu, że łączenie z internetem jest wyłączone

### Requirement: Zakres danych wysyłanych do serwisu
Zapytanie do serwisu SHALL zawierać tylko dane potrzebne do danego działania: dane logowania tego serwisu, QSO wybrane do wysłania albo sprawdzany znak oraz parametry wymagane przez serwis. Program MUST NOT wysyłać do serwisu danych logowania innego serwisu ani QSO, których działanie nie obejmuje.

#### Scenario: Dane logowania dwóch serwisów
- **GIVEN** dwa włączone serwisy z różnymi hasłami
- **WHEN** program łączy się z pierwszym serwisem
- **THEN** zapytanie nie zawiera loginu, hasła ani klucza drugiego serwisu

### Requirement: Połączenie szyfrowane
Program SHALL łączyć się z serwisami wyłącznie połączeniem szyfrowanym (HTTPS) ze sprawdzeniem certyfikatu serwera. Gdy połączenia szyfrowanego nie da się nawiązać albo certyfikat jest nieprawidłowy, program MUST przerwać działanie i MUST NOT ponawiać go połączeniem nieszyfrowanym.

#### Scenario: Nieprawidłowy certyfikat
- **GIVEN** włączony serwis, którego serwer przedstawia nieprawidłowy certyfikat
- **WHEN** program łączy się z serwisem
- **THEN** program przerywa działanie bez wysyłania danych logowania i nie próbuje połączenia nieszyfrowanego

### Requirement: Praca serwisów w tle
Połączenia z serwisami SHALL odbywać się w tle i MUST NOT blokować pracy w oknach programu. Wynik działania SHALL być pokazany na pasku stanu, a błędy działań MUST NOT wyświetlać okien z komunikatem.

#### Scenario: Wpisywanie QSO podczas wysyłki
- **GIVEN** trwa połączenie z serwisem
- **WHEN** użytkownik wpisuje i zapisuje QSO w New QSO
- **THEN** QSO zapisuje się bez czekania na koniec połączenia

### Requirement: Odrzucone dane logowania
Gdy serwis odrzuci dane logowania, program SHALL przerwać działanie i MUST NOT ponawiać automatycznie żadnego działania tego serwisu, dopóki użytkownik nie zmieni jego danych logowania albo nie wyłączy i ponownie nie włączy serwisu. Program SHALL pokazać na pasku stanu, że dane logowania zostały odrzucone.

#### Scenario: Błędne hasło
- **GIVEN** włączony serwis z błędnym hasłem
- **WHEN** serwis odrzuca dane logowania
- **THEN** program pokazuje, że dane logowania zostały odrzucone, i nie łączy się z serwisem samodzielnie, dopóki użytkownik nie zmieni hasła

### Requirement: Dane logowania przechowywane lokalnie
Dane logowania serwisów (login, hasło, klucz API) SHALL być ustawieniami tej kopii programu, przechowywanymi lokalnie. Program MUST NOT zapisywać ich w logu ani w plikach eksportu.

#### Scenario: Eksport logu
- **GIVEN** włączony serwis z wpisanym hasłem
- **WHEN** użytkownik eksportuje log do pliku ADIF
- **THEN** plik nie zawiera loginu, hasła ani klucza żadnego serwisu

### Requirement: Szyfrowanie haseł i kluczy w pliku ustawień
Hasła i klucze API SHALL być zapisane w pliku ustawień w postaci zaszyfrowanej losowym kluczem tej kopii programu. Klucz MUST być przechowywany w osobnym pliku w katalogu danych programu, dostępnym tylko dla właściciela konta systemu, gdzie system na to pozwala. Plik ustawień MUST NOT zawierać jawnej wartości hasła ani klucza API.

#### Scenario: Podgląd pliku ustawień
- **GIVEN** serwis z hasłem „tajne123”
- **WHEN** użytkownik otwiera plik ustawień edytorem tekstu
- **THEN** plik nie zawiera tekstu „tajne123”, a pole hasła ma zaszyfrowaną wartość

#### Scenario: Plik ustawień na innym komputerze
- **GIVEN** plik ustawień z zaszyfrowanym hasłem skopiowany na inny komputer bez pliku klucza
- **WHEN** program startuje z tym plikiem
- **THEN** hasło jest traktowane jako niewpisane, a pozostałe ustawienia działają

### Requirement: Brak klucza kopii programu
Gdy pliku klucza brakuje albo nie da się nim odszyfrować zapisanej wartości, program SHALL traktować ją jako niewpisaną i MUST NOT łączyć się z serwisem, który jej wymaga. Program MUST zachować pozostałe ustawienia i SHALL wskazać w Ustawieniach serwisu, że hasło trzeba wpisać ponownie. Nowy klucz SHALL powstać przy pierwszym zapisie hasła.

#### Scenario: Usunięty plik klucza
- **GIVEN** włączony serwis z zapisanym hasłem i usunięty plik klucza
- **WHEN** program startuje
- **THEN** program nie łączy się z serwisem, a Ustawienia serwisu wskazują, że hasło trzeba wpisać ponownie

### Requirement: Maskowanie haseł i kluczy
Pola haseł i kluczy API w Ustawieniach SHALL pokazywać znaki maskujące zamiast wpisanej wartości. Program MUST NOT pokazywać tych wartości na pasku stanu, w Dzienniku programu ani w komunikatach błędów. Pole MUST NOT mieć stałej informacji o zakresie ochrony hasła.

#### Scenario: Wpisanie hasła
- **WHEN** użytkownik wpisuje hasło w Ustawieniach serwisu
- **THEN** pole pokazuje znaki maskujące, bez ostrzeżenia o ochronie hasła obok

### Requirement: Wpisy serwisów w Dzienniku
OxiLog SHALL dodawać wpis INFO przed każdym działaniem serwisu (nazwa serwisu, rodzaj działania, liczba QSO) i po jego powodzeniu (wynik). Działanie nieudane MUST dać wpis ERROR z nazwą serwisu i przyczyną. Szczegóły zapytania i odpowiedzi MUST być wpisami DEBUG.

#### Scenario: Udane działanie
- **GIVEN** włączony serwis
- **WHEN** program wysyła do niego 3 QSO i serwis je przyjmuje
- **THEN** Dziennik ma wpis INFO o rozpoczęciu wysyłki 3 QSO do serwisu i wpis INFO o jej wyniku

#### Scenario: Odrzucone logowanie w Dzienniku
- **WHEN** serwis odrzuca dane logowania
- **THEN** Dziennik ma wpis ERROR z nazwą serwisu i informacją o odrzuconych danych logowania

### Requirement: Dziennik bez danych tajnych
Wpisy w Dzienniku programu i na konsoli MUST NOT zawierać haseł, kluczy API, tokenów sesji ani pliku klucza kopii programu. Adresy zapytań we wpisach MUST być podane bez parametrów zawierających te wartości.

#### Scenario: Diagnostyka zapytania
- **GIVEN** program uruchomiony z argumentem `--debug` i serwis z hasłem „tajne123”
- **WHEN** program łączy się z serwisem
- **THEN** żaden wpis w Dzienniku ani na konsoli nie zawiera tekstu „tajne123”

### Requirement: Wpis o kluczu kopii programu
OxiLog SHALL dodać wpis INFO przy utworzeniu nowego klucza kopii programu oraz wpis WARN, gdy zapisanej wartości nie da się odszyfrować, z nazwą serwisu i informacją, że hasło trzeba wpisać ponownie.

#### Scenario: Nie da się odszyfrować hasła
- **GIVEN** zapisane hasło serwisu i plik klucza z innej instalacji
- **WHEN** program startuje
- **THEN** Dziennik ma wpis WARN z nazwą serwisu i informacją, że hasło trzeba wpisać ponownie

### Requirement: Jedno konto na serwis
Każdy serwis SHALL mieć jedno konto w tej kopii programu. Konto serwisu, który przyjmuje QSO, MUST mieć znak stacji (podany w Ustawieniach albo wynikający z konta lub certyfikatu). Program SHALL wysyłać do serwisu tylko QSO, których efektywny znak stacji jest równy znakowi konta, bez rozróżniania wielkości liter.

#### Scenario: QSO z innym znakiem stacji
- **GIVEN** konto serwisu ze znakiem SP9ABC i QSO do wysłania ze znakami stacji SP9ABC i SP9ABC/P
- **WHEN** użytkownik wysyła oczekujące QSO do serwisu
- **THEN** program wysyła tylko QSO ze znakiem SP9ABC, a raport podaje 1 QSO pominięte z powodu innego znaku stacji

### Requirement: Polecenia serwisów w menu
Polecenia wysyłki i pobierania LoTW i eQSL SHALL być w menu QSL, a Club Log w menu Synchronizacja, pod kreską po poleceniach sieciowych, także w natywnym menu macOS. Polecenia MUST być widoczne zawsze, także przy wyłączonym serwisie. Polecenie MUST być niedostępne, gdy serwis jest wyłączony albo nie ma danych logowania, żaden log nie jest otwarty, trwa inne działanie tego samego serwisu albo serwis nie może teraz wykonać tego polecenia.

#### Scenario: Brak otwartego logu
- **GIVEN** włączony Club Log i żaden otwarty log
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** polecenie Club Log jest widoczne i niedostępne

#### Scenario: Wyłączony serwis
- **GIVEN** otwarty log, wyłączony LoTW i włączony eQSL z danymi logowania
- **WHEN** użytkownik otwiera menu QSL
- **THEN** wysyłka i pobieranie LoTW są widoczne i niedostępne, a wysyłka i pobieranie eQSL są dostępne

#### Scenario: Włączenie serwisu
- **GIVEN** otwarty log i wyłączony eQSL z zapisanymi danymi logowania
- **WHEN** użytkownik włącza eQSL w Ustawieniach i otwiera menu QSL
- **THEN** wysyłka i pobieranie eQSL są dostępne bez ponownego uruchomienia programu

#### Scenario: LoTW bez TQSL
- **GIVEN** otwarty log, włączony LoTW z danymi logowania i brak TQSL w systemie
- **WHEN** użytkownik otwiera menu QSL
- **THEN** „Wyślij oczekujące do LoTW” jest widoczne i niedostępne, a „Pobierz potwierdzenia z LoTW” jest dostępne

#### Scenario: Działanie w toku
- **GIVEN** otwarty log, włączone LoTW i eQSL z danymi logowania i trwające pobieranie z eQSL
- **WHEN** użytkownik otwiera menu QSL
- **THEN** wysyłka i pobieranie eQSL są niedostępne, a pobieranie z LoTW jest dostępne

#### Scenario: Club Log w menu Synchronizacja
- **GIVEN** otwarty log i wyłączony Club Log
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** menu ma kolejno: „Udostępnij log”, „Logi w sieci…”, kreskę i niedostępne „Wyślij oczekujące do Club Log”

#### Scenario: Menu Log bez serwisów
- **GIVEN** otwarty log i włączone LoTW, eQSL i Club Log
- **WHEN** użytkownik otwiera menu Log
- **THEN** menu nie ma podmenu „Serwisy” ani poleceń serwisów

### Requirement: Wysyłka oczekujących QSO
Polecenie „Wyślij oczekujące” SHALL wysłać do serwisu wszystkie QSO otwartego logu ze stanem „do wysłania” w tym serwisie (dla Club Log także „zmienione po wysłaniu”) i ze znakiem stacji konta. QSO przyjęte przez serwis albo zgłoszone jako już obecne MUST dostać stan „wysłane” z bieżącą datą UTC. Pozostałe MUST zachować stan.

#### Scenario: Część QSO odrzucona
- **GIVEN** 3 QSO do wysłania, z których serwis przyjmuje 2, a jedno odrzuca z podaniem przyczyny
- **WHEN** użytkownik wysyła oczekujące QSO
- **THEN** 2 QSO mają stan „wysłane” z dzisiejszą datą, a odrzucone QSO ma nadal stan „do wysłania”

#### Scenario: QSO oznaczone „nie wysyłać”
- **GIVEN** QSO ze stanem „nie wysyłać” w serwisie
- **WHEN** użytkownik wysyła oczekujące QSO do tego serwisu
- **THEN** program nie wysyła tego QSO

### Requirement: Raport wysyłki
Po wysyłce program SHALL pokazać raport: liczbę QSO wysłanych, już obecnych w serwisie, odrzuconych (ze znakiem, czasem i przyczyną z serwisu) i pominiętych z powodu innego znaku stacji. Gdy nie ma QSO do wysłania, program SHALL pokazać to na pasku stanu bez łączenia się z serwisem.

#### Scenario: Nic do wysłania
- **GIVEN** log bez QSO ze stanem „do wysłania” w serwisie
- **WHEN** użytkownik wysyła oczekujące QSO
- **THEN** pasek stanu informuje, że nie ma QSO do wysłania, a program nie łączy się z serwisem

### Requirement: Pobieranie potwierdzeń z serwisu
Polecenie „Pobierz potwierdzenia” SHALL pobrać z serwisu potwierdzenia otrzymane od ostatniego udanego pobrania do otwartego logu (przy pierwszym pobraniu: wszystkie) i zastosować je według zasad importu potwierdzeń z ADIF, z tym samym raportem. Chwilę udanego pobrania program MUST zapisać w logu, osobno dla każdego serwisu.

#### Scenario: Drugie pobranie
- **GIVEN** log, do którego pobrano potwierdzenia z serwisu 2026-12-10
- **WHEN** użytkownik pobiera potwierdzenia z tego serwisu 2026-12-20
- **THEN** program prosi serwis tylko o potwierdzenia otrzymane od 2026-12-10, stosuje je do logu i pokazuje raport importu

#### Scenario: Nieudane pobranie
- **GIVEN** log z zapisanym ostatnim pobraniem z 2026-12-10
- **WHEN** pobieranie z serwisu kończy się błędem
- **THEN** żadne QSO się nie zmienia, a data ostatniego pobrania pozostaje 2026-12-10

### Requirement: Wpisy wysyłki i pobierania w Dzienniku
OxiLog SHALL dodawać wpis INFO z liczbami z raportu po każdej wysyłce i każdym pobraniu potwierdzeń, oraz wpis WARN dla każdego QSO odrzuconego przez serwis, ze znakiem, czasem QSO i przyczyną.

#### Scenario: Odrzucone QSO w Dzienniku
- **GIVEN** serwis odrzuca QSO z DL1ABC z 12:34 UTC z przyczyną „Bad mode”
- **WHEN** wysyłka się kończy
- **THEN** Dziennik ma wpis WARN z DL1ABC, 12:34 UTC i przyczyną „Bad mode” oraz wpis INFO z liczbami z raportu
