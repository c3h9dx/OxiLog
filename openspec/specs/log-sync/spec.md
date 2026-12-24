# log-sync Specification

## Purpose

Określa uzgadnianie Profili QSO i QSO między logiem terenowym (slave) a logiem głównym (master): wysyłkę profili na slave, import QSO na master, raport i wpisy w Dzienniku.

## Requirements

### Requirement: Porównanie Profili QSO
Dwa Profile QSO SHALL być uznane za takie same, gdy mają tę samą nazwę i te same wartości wszystkich pól stacji razem z identyfikatorem zawodów. Blokada profilu MUST NOT wpływać na porównanie.

#### Scenario: Inny rok w nazwie
- **GIVEN** profile „SP DX 2025” i „SP DX 2026” z takimi samymi polami stacji i identyfikatorem zawodów
- **WHEN** program je porównuje
- **THEN** profile są różne

#### Scenario: Różna blokada
- **GIVEN** ten sam profil, na masterze zablokowany, a na slave niezablokowany
- **WHEN** program je porównuje
- **THEN** profile są takie same

### Requirement: Wysyłka profili na slave
Przy wysyłce profili z mastera slave SHALL utworzyć każdy profil, którego identyfikatora nie ma, z tym samym identyfikatorem, nazwą i polami. Utworzony profil MUST być na slave zablokowany, niezależnie od blokady na masterze. Profil o tym samym identyfikatorze i takich samych danych MUST zostać bez zmian, także blokady, i być podany w wyniku jako już obecny.

#### Scenario: Nowy profil aktywacji
- **GIVEN** slave bez profilu „SOTA SP/BZ-001”, który na masterze jest niezablokowany
- **WHEN** master wysyła ten profil
- **THEN** slave ma zablokowany profil z tym samym identyfikatorem i danymi, a na masterze profil pozostaje niezablokowany

#### Scenario: Blokada zdjęta na slave
- **GIVEN** wysłany wcześniej profil, z którego na slave zdjęto blokadę bez zmiany danych
- **WHEN** master wysyła go ponownie
- **THEN** profil na slave pozostaje niezablokowany, a wynik podaje go jako już obecny

#### Scenario: Ponowna wysyłka
- **GIVEN** slave z profilem wysłanym wcześniej i niezmienionym
- **WHEN** master wysyła go ponownie
- **THEN** slave się nie zmienia, a wynik podaje jeden profil już obecny

### Requirement: Niezgodny profil przy wysyłce na slave
Gdy co najmniej jeden wysyłany profil ma na slave ten sam identyfikator i inne dane, wysyłka SHALL zakończyć się błędem, a slave MUST pozostać bez zmian, także dla pozostałych profili. Błąd MUST podawać każdy niezgodny profil i jego różniące się pola z wartościami mastera i slave.

#### Scenario: Jeden z dwóch profili niezgodny
- **GIVEN** slave z profilem „SOTA SP/BZ-001” z lokatorem KN09ab, który na masterze ma lokator KN09ac
- **WHEN** master wysyła ten profil i drugi, nieobecny na slave
- **THEN** slave nie dostaje żadnego profilu, a błąd podaje „SOTA SP/BZ-001” i lokator: master KN09ac, slave KN09ab

#### Scenario: Zmieniona nazwa
- **GIVEN** profil o tym samym identyfikatorze, którego na slave zmieniono tylko nazwę
- **WHEN** master go wysyła
- **THEN** wysyłka kończy się błędem, który podaje obie nazwy

### Requirement: Ostrzeżenie o takim samym profilu
Gdy profil do utworzenia ma taką samą nazwę i dane jak istniejący profil o innym identyfikatorze, program SHALL przed zapisem ostrzec o duplikacie i wymagać potwierdzenia. Dotyczy to wysyłki profili na slave i importu na master. Bez potwierdzenia program MUST NOT niczego zapisać.

#### Scenario: Profil założony ręcznie na slave
- **GIVEN** slave z ręcznie założonym profilem o nazwie i danych takich jak wysyłany, z innym identyfikatorem
- **WHEN** master wysyła profil, a użytkownik potwierdza ostrzeżenie
- **THEN** slave ma oba profile

#### Scenario: Rezygnacja
- **WHEN** użytkownik nie potwierdza ostrzeżenia
- **THEN** docelowy log pozostaje bez zmian

### Requirement: Odpowiednik profilu na masterze
Dla każdego profilu ze slave program SHALL ustalić profil na masterze: najpierw profil o tym samym identyfikatorze i takich samych danych; gdy profil o tym identyfikatorze ma inne dane, inny profil o takiej samej nazwie i danych. Profil, którego identyfikatora nie ma na masterze, MUST zostać utworzony z tym samym identyfikatorem, jeśli używa go nowe QSO.

#### Scenario: Profil z mastera wraca z QSO
- **GIVEN** profil wysłany z mastera i niezmieniony po obu stronach
- **WHEN** użytkownik importuje ze slave QSO zapisane w tym profilu
- **THEN** QSO są powiązane z istniejącym profilem mastera i nie powstaje żaden profil

#### Scenario: Kolejna edycja zawodów
- **GIVEN** master z profilem „SP DX 2025” i slave z profilem „SP DX 2026” o innym identyfikatorze i takich samych polach stacji
- **WHEN** użytkownik importuje nowe QSO ze slave
- **THEN** na masterze powstaje profil „SP DX 2026”, a QSO są powiązane z nim

### Requirement: Kopia zmienionego profilu
Gdy nowe QSO używa profilu, którego identyfikator jest na masterze z innymi danymi i który nie ma odpowiednika, program SHALL przed zapisem zapytać raz o wszystkie takie profile: anulować import albo utworzyć kopie. Kopia MUST mieć nowy identyfikator oraz nazwę, pola i blokadę ze slave, a nowe QSO MUST być z nią powiązane. Istniejący profil MUST NOT się zmienić.

#### Scenario: Utworzenie kopii
- **GIVEN** profil „SOTA SP/BZ-001” z lokatorem KN09ab na masterze i KN09ac na slave oraz 10 nowych QSO w tym profilu
- **WHEN** użytkownik importuje QSO i wybiera utworzenie kopii
- **THEN** master ma dwa profile „SOTA SP/BZ-001”, 10 QSO należy do kopii z lokatorem KN09ac, a wcześniejszy profil ma nadal KN09ab

#### Scenario: Anulowanie
- **WHEN** użytkownik wybiera anulowanie
- **THEN** master nie dostaje żadnego QSO ani profilu, także z profili niewymagających kopii

#### Scenario: Następny import po utworzeniu kopii
- **GIVEN** kopia utworzona przy poprzednim imporcie i 5 kolejnych QSO w niezmienionym od tego czasu profilu slave
- **WHEN** użytkownik importuje ponownie
- **THEN** program nie pyta o kopię, 5 QSO trafia do istniejącej kopii, a 10 poprzednich to ponownie zaimportowane

### Requirement: Profile bez nowych QSO
Import SHALL tworzyć profile i pytać o kopie albo duplikaty tylko dla profili, których używa co najmniej jedno nowe QSO.

#### Scenario: Profil poprawiony po imporcie
- **GIVEN** 30 QSO zaimportowanych wcześniej, a potem zmieniony lokator ich profilu na slave
- **WHEN** użytkownik importuje ponownie, a slave nie ma nowych QSO
- **THEN** program o nic nie pyta, nie tworzy profilu i podaje 30 niezgodnych QSO

#### Scenario: Nieużywany profil
- **GIVEN** slave z profilem bez żadnego QSO
- **WHEN** użytkownik importuje nowe QSO z innego profilu
- **THEN** master nie dostaje nieużywanego profilu

### Requirement: QSO obecne na masterze
QSO ze slave, którego identyfikator jest na masterze, SHALL być ponownie zaimportowane, gdy jego dane i odpowiednik profilu są takie same, a w przeciwnym razie niezgodne. Profil bez odpowiednika MUST dawać niezgodność. Import MUST NOT zmieniać QSO, które już jest na masterze.

#### Scenario: Drugi import bez zmian
- **GIVEN** log slave zaimportowany w całości
- **WHEN** użytkownik importuje go drugi raz
- **THEN** wszystkie QSO są ponownie zaimportowane, a master się nie zmienia

#### Scenario: Raport poprawiony na slave
- **GIVEN** zaimportowane QSO, w którym na slave zmieniono potem raport odebrany z 59 na 57
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest niezgodne, a na masterze ma nadal raport 59

#### Scenario: QSO przepięte na masterze
- **GIVEN** zaimportowane QSO, które na masterze przepięto z „SP DX 2025” do „SP DX 2026”
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest niezgodne i pozostaje w „SP DX 2026”

### Requirement: Dane pomijane w porównaniu QSO
Porównanie QSO SHALL pomijać stany wysłania i potwierdzenia (LoTW, eQSL, Club Log, karta QSL), drogę wysłania własnej karty i managera QSL oraz DXCC, kontynent i strefy korespondenta. Różnica w każdym innym polu MUST dawać niezgodność, także gdy pole jest wypełnione tylko po jednej stronie.

#### Scenario: QSO wysłane i potwierdzone na masterze
- **GIVEN** zaimportowane QSO, które z mastera wysłano do LoTW i którego potwierdzenie nie zmieniło innych pól niż DXCC i strefy
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest ponownie zaimportowane, nie niezgodne

#### Scenario: Lokator uzupełniony na masterze
- **GIVEN** zaimportowane QSO bez lokatora, któremu potwierdzenie LoTW na masterze dodało lokator JO90
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest niezgodne, a na masterze ma nadal lokator JO90

#### Scenario: Karta obsłużona na masterze
- **GIVEN** zaimportowane QSO, któremu na masterze ustawiono managera SP9ZZ i własną kartę „wysłana” przez biuro
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest ponownie zaimportowane, nie niezgodne, a na masterze karta jest nadal „wysłana”

### Requirement: Podwójnie zalogowane QSO
QSO ze slave, którego identyfikatora nie ma na masterze, SHALL być podwójnie zalogowane i pominięte, gdy master ma QSO z tym samym znakiem, pasmem i emisją, z czasem różnym najwyżej o 5 minut. Porównanie MUST pomijać QSO mastera, których identyfikatory są na slave, i MUST NOT porównywać QSO ze slave między sobą.

#### Scenario: QSO wcześniej przeniesione przez ADIF
- **GIVEN** master z QSO zaimportowanym z pliku ADIF wyeksportowanego ze slave
- **WHEN** użytkownik importuje ze slave to samo QSO
- **THEN** QSO jest podwójnie zalogowane i nie zostaje dodane

#### Scenario: Dwa bliskie QSO na slave
- **GIVEN** slave z dwoma QSO z DL1ABC na 20M w CW o 12:30 i 12:33, z których pierwsze jest już na masterze
- **WHEN** użytkownik importuje ponownie
- **THEN** pierwsze QSO jest ponownie zaimportowane, a drugie zostaje dodane

### Requirement: Zapis nowych QSO
Pozostałe QSO ze slave SHALL być nowe i zapisane z tym samym identyfikatorem i wszystkimi danymi, w tym nadpisaniami pól stacji, stanami wysłania, potwierdzeniami i polami dodatkowymi. QSO bez profilu MUST pozostać bez profilu.

#### Scenario: QSO wysłane już ze slave
- **GIVEN** nowe QSO ze stanem LoTW „wysłane” na slave
- **WHEN** użytkownik je importuje
- **THEN** na masterze QSO ma stan LoTW „wysłane” z tą samą datą

#### Scenario: QSO usunięte na masterze
- **GIVEN** zaimportowane QSO, które potem usunięto na masterze
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest nowe i wraca do logu

### Requirement: Import w całości albo wcale
Import SHALL zapisać wszystkie potrzebne profile i nowe QSO albo niczego. Dane ze slave, które są niepoprawne albo niespójne (powtórzony identyfikator, QSO z profilem, którego nie ma w danych), MUST odrzucić cały import. Gdy między pytaniem a zapisem zmieni się zestaw profili wymagających zgody, program MUST zapytać ponownie.

#### Scenario: Błąd zapisu w trakcie
- **WHEN** zapis jednego z nowych QSO się nie powiedzie
- **THEN** master ma te same QSO i profile co przed importem

#### Scenario: Niespójne dane
- **WHEN** dane ze slave zawierają QSO z identyfikatorem profilu, którego w nich nie ma
- **THEN** import kończy się błędem, a master się nie zmienia

#### Scenario: Zmiana po pytaniu
- **GIVEN** użytkownik zgodził się na kopię jednego profilu
- **WHEN** przed zapisem na masterze zmieni się drugi profil i też wymaga kopii
- **THEN** program nie zapisuje niczego i pyta o oba profile

### Requirement: Raport importu ze slave
Po imporcie program SHALL podać liczby QSO: nowych, ponownie zaimportowanych, podwójnie zalogowanych i niezgodnych oraz liczbę utworzonych profili. Niezgodne, a po nich podwójnie zalogowane, MUST być problematycznymi wpisami (`adif-exchange`) z danymi ze slave. Komentarz podwójnie zalogowanego MUST podawać odpowiadające QSO mastera, a niezgodnego różniące się pola z wartościami obu stron. Każdy komentarz MUST wskazywać QSO w logu mastera.

#### Scenario: Import mieszany
- **GIVEN** slave z 47 nowymi QSO, 12 niezmienionymi od poprzedniego importu i jednym ze zmienionym raportem
- **WHEN** użytkownik importuje
- **THEN** raport podaje 47 nowych, 12 ponownie zaimportowanych, 0 podwójnie zalogowanych i 1 niezgodne, a komentarz jedynego problematycznego wpisu podaje raport mastera i slave

#### Scenario: Różnica z profilu
- **GIVEN** zaimportowane QSO, którego profil ma teraz na slave inny lokator stacji
- **WHEN** użytkownik importuje ponownie
- **THEN** komentarz wpisu podaje lokator stacji z mastera i ze slave, a rekord ma `MY_GRIDSQUARE` ze slave

#### Scenario: Podwójnie zalogowane QSO
- **GIVEN** master z QSO z DL1ABC na 20M w CW o 12:30 i slave z tą samą łącznością o 12:32 pod innym identyfikatorem
- **WHEN** użytkownik importuje i otwiera problematyczne wpisy
- **THEN** rekord ma `TIME_ON` 123200, a komentarz podaje QSO mastera z czasem 12:30

#### Scenario: Rekord jak w eksporcie
- **GIVEN** niezgodne QSO, które na slave ma profil „SOTA”, własny szczyt z profilu i pole dodatkowe `NOTES`
- **WHEN** użytkownik otwiera problematyczne wpisy
- **THEN** rekord ma te same pola co w eksporcie ADIF tego QSO na slave, także `APP_OXILOG_PROFILE_NAME`, `MY_SOTA_REF` i `NOTES`

### Requirement: Wpisy synchronizacji w Dzienniku
Udany import i udana wysyłka profili SHALL dodać wpis INFO z liczbami, a każde niezgodne QSO wpis WARN ze znakiem, czasem i różnicami. Import albo wysyłka zakończone błędem MUST dodać wpis ERROR z przyczyną. Czekanie na zgodę MUST dodać wpis DEBUG. Wpisy są po angielsku.

#### Scenario: Udany import
- **WHEN** import dodaje 47 QSO i jeden profil, a jedno QSO jest niezgodne
- **THEN** Dziennik ma wpis INFO `Log sync: import completed: new=47, already_imported=12, double_logged=0, mismatched=1, profiles_created=1` i wpis WARN `Log sync: DL1ABC 2026-12-20 12:30 UTC differs: RST_RCVD master 59, slave 57`

#### Scenario: Udana wysyłka profili
- **WHEN** slave tworzy dwa profile, a jeden już ma
- **THEN** wpis INFO to `Log sync: profiles received: created=2, already_present=1`

#### Scenario: Odrzucona wysyłka profili
- **WHEN** wysyłka kończy się błędem z powodu profilu „SOTA SP/BZ-001”
- **THEN** wpis ERROR to `Log sync: profiles rejected: "SOTA SP/BZ-001" differs: MY_GRIDSQUARE master KN09AC, slave KN09AB`

### Requirement: Własna karta w nowych QSO ze slave
Nowe QSO ze slave SHALL być zapisane na masterze ze stanem własnej karty, datą wysłania, drogą i managerem ze slave.

#### Scenario: Karta w kolejce na slave
- **GIVEN** nowe QSO na slave z kartą „w kolejce do druku”, drogą „biuro” i managerem SP9ZZ
- **WHEN** użytkownik je importuje
- **THEN** QSO na masterze ma ten sam stan, drogę i managera

### Requirement: Stany potwierdzeń w nowych QSO ze slave
Nowe QSO ze slave SHALL mieć na masterze te same stany potwierdzeń LoTW, eQSL i karty QSL co na slave, także zamówione i pomijane. Stan spoza listy MUST przerwać import tak jak inne niepoprawne dane.

#### Scenario: Zamówiona karta na slave
- **GIVEN** na slave nowe QSO z kartą QSL w stanie R
- **WHEN** użytkownik importuje QSO ze slave na masterze
- **THEN** QSO na masterze ma kartę QSL w stanie R

#### Scenario: Nieznany stan
- **WHEN** slave przysyła QSO ze stanem potwierdzenia LoTW X
- **THEN** import kończy się błędem, a log mastera pozostaje bez zmian
