# Spec Delta

## Purpose

Określa pracę z logiem PostgreSQL bez połączenia z serwerem: lokalną kopię logu, bufor nowych QSO i ich wysłanie po powrocie połączenia.

## ADDED Requirements

### Requirement: Lokalna kopia logu
Program SHALL trzymać na dysku kopię QSO, Profili QSO i operatorów logu PostgreSQL, osobną dla każdego logu. Kopia MUST powstać przy pierwszym otwarciu logu i obejmować później zmiany własne i innych stacji. Kopii MUST NOT dać się otworzyć jako zwykłego logu z pliku.

#### Scenario: QSO innej stacji w kopii
- **GIVEN** stacja B z otwartym logiem i QSO zapisane przez stację A, widoczne na stacji B
- **WHEN** stacja B traci połączenie i program jest uruchamiany ponownie bez sieci
- **THEN** otwarty log zawiera to QSO

#### Scenario: Otwarcie pliku kopii
- **WHEN** użytkownik wybiera plik kopii w „Otwórz log”
- **THEN** program odmawia i podaje, że to lokalna kopia logu PostgreSQL

### Requirement: Przejście w tryb offline
Gdy połączenie z serwerem zostanie utracone albo serwer przestanie odpowiadać, program SHALL sam przejść w tryb offline i zostawić log otwarty. Pasek stanu MUST pokazywać tryb offline i liczbę QSO czekających na wysłanie.

#### Scenario: Utrata sieci
- **GIVEN** otwarty log PostgreSQL
- **WHEN** sieć znika i mija najwyżej 15 sekund
- **THEN** pasek stanu pokazuje tryb offline, a okna nadal pokazują QSO

### Requirement: Nowe QSO bez połączenia
W trybie offline nowe QSO, także z WSJT-X, SHALL trafić do bufora na dysku z chwilą zapisu jako czasem QSO albo z czasem podanym przez WSJT-X. Operator MUST dostać takie samo potwierdzenie zapisu jak zwykle. Gdy zapis na dysku się nie uda, program MUST pokazać błąd i zachować wpis.

#### Scenario: Zapis offline
- **GIVEN** tryb offline
- **WHEN** operator zapisuje QSO z DL1ABC o 12:34 UTC
- **THEN** QSO jest w oknie Log, New QSO jest gotowe na następne, a pasek stanu pokazuje jedno czekające QSO

#### Scenario: Zamknięcie programu
- **GIVEN** 5 czekających QSO
- **WHEN** program zostaje zamknięty albo przerwany i uruchomiony ponownie bez sieci
- **THEN** log ma nadal 5 czekających QSO z tymi samymi danymi i czasami

### Requirement: Zerwanie połączenia w trakcie zapisu
Program SHALL zapisywać nowe QSO najpierw na serwerze. Gdy połączenie się nie uda, zostanie zerwane albo serwer nie odpowie w 3 sekundy, to samo QSO MUST trafić do bufora, a program MUST przejść w tryb offline. QSO odrzucone przez serwer z powodu danych albo uprawnień MUST NOT trafić do bufora: program pokazuje błąd i zachowuje wpis.

#### Scenario: Brak odpowiedzi serwera
- **GIVEN** serwer, który przestał odpowiadać
- **WHEN** operator zapisuje QSO, a po nim następne
- **THEN** pierwsze jest potwierdzone najpóźniej po 3 sekundach, a następne od razu

#### Scenario: Odrzucone dane
- **GIVEN** działające połączenie i konto bez prawa zapisu
- **WHEN** operator zapisuje QSO
- **THEN** program pokazuje brak uprawnień, wpis zostaje w New QSO, a bufor jest pusty

### Requirement: Dane dostępne offline
W trybie offline Log, Last QSO, duplikaty, zawody, DXCC, dyplomy, mapa i eksporty do plików SHALL działać na lokalnej kopii razem z buforem.

#### Scenario: Duplikat z bufora
- **GIVEN** tryb offline i czekające QSO z DL1ABC na 20M w CW w aktywnym profilu
- **WHEN** operator wpisuje DL1ABC na 20M w CW
- **THEN** New QSO pokazuje duplikat

#### Scenario: Eksport offline
- **GIVEN** 100 QSO w kopii i 3 w buforze
- **WHEN** użytkownik eksportuje offline cały log do ADIF
- **THEN** plik ma 103 QSO

### Requirement: Działania niedostępne offline
W trybie offline program SHALL blokować edycję i usuwanie QSO z serwera, zmiany Profili QSO, importy, przeliczanie DXCC, oznaczanie kart, wysyłkę i pobieranie w serwisach oraz synchronizację logów. Niedostępne polecenia MUST być nieaktywne, a okno edycji MUST pokazywać dane tylko do odczytu z podaniem przyczyny. Wybór aktywnego profilu i operatora MUST działać.

#### Scenario: QSO z serwera
- **GIVEN** tryb offline
- **WHEN** użytkownik otwiera edycję QSO zapisanego wcześniej na serwerze
- **THEN** okno pokazuje dane, nie pozwala ich zmienić i podaje, że program pracuje offline

#### Scenario: Zmiana profilu
- **GIVEN** tryb offline i profile „Dom” i „SOTA”
- **WHEN** użytkownik wybiera „SOTA” jako aktywny
- **THEN** następne QSO należy do „SOTA”, a pól profilu nie można zmienić

#### Scenario: Utrata sieci w trakcie edycji
- **GIVEN** otwarta edycja QSO z serwera z niezapisaną zmianą
- **WHEN** program przechodzi w tryb offline, a potem wraca połączenie
- **THEN** wpisana zmiana jest nadal w oknie i można ją zapisać

### Requirement: Czekające QSO w oknie Log
Okno Log SHALL oznaczać QSO z bufora: czekające na wysłanie, o niepewnym wyniku zapisu i odrzucone przez serwer. Edycja odrzuconego QSO MUST pokazywać przyczynę odrzucenia.

#### Scenario: Oznaczenie
- **GIVEN** tryb offline i jedno QSO w buforze
- **WHEN** użytkownik patrzy na okno Log
- **THEN** tylko to QSO ma oznaczenie oczekiwania

### Requirement: Poprawianie i usuwanie QSO z bufora
QSO czekające albo odrzucone użytkownik SHALL móc poprawić i usunąć, także offline. QSO, które mogło już dotrzeć na serwer, MUST NOT dać się zmienić ani usunąć do czasu powrotu połączenia; program MUST podać przyczynę.

#### Scenario: Poprawiony znak
- **GIVEN** tryb offline i czekające QSO z DL1ABC
- **WHEN** operator zmienia znak na DL1ABD i wraca połączenie
- **THEN** serwer ma jedno QSO, ze znakiem DL1ABD

#### Scenario: Usunięte przed wysłaniem
- **GIVEN** tryb offline i jedno czekające QSO
- **WHEN** operator je usuwa i wraca połączenie
- **THEN** QSO nie trafia na serwer

#### Scenario: Niepewny wynik
- **GIVEN** QSO, którego zapis na serwerze przerwało zerwanie połączenia
- **WHEN** operator próbuje je poprawić offline
- **THEN** program nie pozwala i podaje, że QSO mogło już trafić na serwer

### Requirement: Powrót połączenia
W trybie offline program SHALL sprawdzać połączenie w tle co najmniej co 15 sekund. Po jego powrocie MUST sam wysłać bufor, wczytać log z serwera i wrócić do zwykłej pracy, bez pytania użytkownika i bez zmiany wpisu w New QSO. Użytkownik SHALL móc też od razu wybrać ponowne połączenie.

#### Scenario: Wysłanie bufora
- **GIVEN** tryb offline, 3 czekające QSO i 2 QSO dodane w tym czasie przez inną stację
- **WHEN** wraca połączenie
- **THEN** serwer ma wszystkie 5 QSO, okno Log pokazuje te 5 QSO, a pasek stanu nie pokazuje trybu offline ani czekających QSO

#### Scenario: Inny log pod tym samym adresem
- **GIVEN** tryb offline i baza, w której w tym czasie utworzono inny log
- **WHEN** program łączy się ponownie
- **THEN** program nie wysyła bufora, pozostaje offline i podaje, że baza zawiera inny log

### Requirement: Wysyłka bez duplikatów
Wysłanie bufora MUST NOT utworzyć drugiego egzemplarza QSO, które już dotarło na serwer, także po przerwaniu wysyłki. QSO MUST opuścić bufor dopiero po potwierdzeniu przez serwer.

#### Scenario: Zgubiona odpowiedź
- **GIVEN** serwer zapisał QSO, a odpowiedź nie dotarła, więc QSO jest w buforze
- **WHEN** wraca połączenie i program wysyła bufor
- **THEN** serwer ma jedno takie QSO, a bufor jest pusty

#### Scenario: Przerwana wysyłka
- **GIVEN** 10 czekających QSO
- **WHEN** połączenie zrywa się po wysłaniu czterech, a potem wraca
- **THEN** serwer ma 10 QSO, każde raz

### Requirement: QSO odrzucone przy wysyłce bufora
Odrzucenie jednego QSO przez serwer MUST NOT zatrzymać wysyłki pozostałych. Odrzucone QSO SHALL zostać w buforze z przyczyną, a program MUST pokazać ich liczbę. Program SHALL wysłać je ponownie po poprawieniu, na polecenie użytkownika i przy następnym otwarciu logu.

#### Scenario: Jedno odrzucone
- **GIVEN** 3 czekające QSO, z których serwer odrzuca jedno
- **WHEN** program wysyła bufor
- **THEN** dwa są na serwerze, trzecie jest w oknie Log oznaczone jako odrzucone, a pasek stanu podaje jedno odrzucone QSO

### Requirement: Profil QSO przy wysyłce bufora
QSO z bufora SHALL dziedziczyć dane stacji z Profilu QSO w postaci z serwera. Gdy profilu nie ma już na serwerze, program MUST go odtworzyć z lokalnej kopii z tym samym identyfikatorem i pokazać komunikat z jego nazwą.

#### Scenario: Profil usunięty na serwerze
- **GIVEN** czekające QSO w profilu „SOTA”, który inna stacja usunęła
- **WHEN** program wysyła bufor
- **THEN** serwer ma znów profil „SOTA” i to QSO, a program pokazuje komunikat o odtworzeniu profilu

#### Scenario: Profil zmieniony na serwerze
- **GIVEN** czekające QSO w profilu „Dom”, w którym inna stacja zmieniła lokator na JO90AB
- **WHEN** program wysyła bufor
- **THEN** QSO ma efektywny lokator JO90AB

### Requirement: Otwarcie logu bez połączenia
Gdy serwer jest niedostępny, a na tym komputerze jest kopia wybranego logu, program SHALL otworzyć log w trybie offline, przy starcie programu i z okna połączenia. Bez kopii MUST pokazać błąd połączenia. Odrzucone logowanie, błąd certyfikatu i niezgodny schemat MUST być błędami także wtedy, gdy kopia istnieje.

#### Scenario: Wyjazd z laptopem
- **GIVEN** log otwarty wczoraj na tym laptopie
- **WHEN** użytkownik uruchamia program bez sieci
- **THEN** log otwiera się offline ze wszystkimi QSO z kopii, a nowe QSO trafiają do bufora

#### Scenario: Nowy komputer
- **GIVEN** komputer, na którym logu jeszcze nie otwierano
- **WHEN** użytkownik próbuje otworzyć log przy niedostępnym serwerze
- **THEN** program pokazuje błąd połączenia

### Requirement: Numery łączności offline
W trybie offline program SHALL proponować numer według reguły numeracji łączności, licząc z kopii i bufora. Przy wysyłce bufora MUST NOT zmieniać nadanych numerów, także gdy inna stacja użyła tych samych.

#### Scenario: Ten sam numer na dwóch stacjach
- **GIVEN** stacja B offline z QSO o numerze 15 w buforze i QSO stacji A o numerze 15 na serwerze
- **WHEN** stacja B wysyła bufor
- **THEN** serwer ma oba QSO z numerem 15

### Requirement: Stan wysłania do serwisu po utracie połączenia
Gdy serwis przyjmie QSO, a połączenia z bazą nie ma, program SHALL zapamiętać na dysku stan „wysłane” tych QSO i zapisać go na serwerze po powrocie połączenia.

#### Scenario: Zerwanie po wysyłce do LoTW
- **GIVEN** 20 QSO przyjętych przez LoTW i połączenie z bazą zerwane przed zapisem ich stanu
- **WHEN** połączenie wraca
- **THEN** te 20 QSO ma stan „wysłane” z datą wysyłki i nie jest wysyłane ponownie
