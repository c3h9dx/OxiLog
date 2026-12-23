# log-sync-network Specification

## Purpose

Określa udostępnianie logu w sieci lokalnej, wykrywanie udostępnionych logów przez inną kopię programu, przesyłanie logu i Profili QSO oraz okna i wpisy w Dzienniku z tym związane.

## Requirements

### Requirement: Polecenia menu Synchronizacja
Menu Synchronizacja SHALL zawierać polecenia „Udostępnij log” i „Logi w sieci…”, także w natywnym menu macOS. Oba MUST być niedostępne bez otwartego logu. Włączone udostępnianie MUST być zaznaczone przy poleceniu „Udostępnij log”, a ponowne wybranie MUST je wyłączać.

#### Scenario: Brak otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** oba polecenia są nieaktywne

#### Scenario: Wyłączenie udostępniania
- **GIVEN** włączone udostępnianie
- **WHEN** użytkownik ponownie wybiera „Udostępnij log”
- **THEN** udostępnianie się kończy, a zaznaczenie znika

### Requirement: Czas udostępniania logu
Udostępnianie SHALL być wyłączone po każdym uruchomieniu programu i działać tylko po wybraniu polecenia. Program MUST zakończyć je przy zamknięciu albo zmianie logu i przy zamknięciu programu. Gdy udostępnianie jest wyłączone, program MUST NOT ogłaszać logu ani przyjmować połączeń.

#### Scenario: Ponowne uruchomienie
- **GIVEN** program zamknięty przy włączonym udostępnianiu
- **WHEN** użytkownik uruchamia go ponownie z tym samym logiem
- **THEN** log nie jest udostępniony

#### Scenario: Otwarcie innego logu
- **GIVEN** włączone udostępnianie logu A
- **WHEN** użytkownik otwiera log B
- **THEN** udostępnianie się kończy, a log B nie jest udostępniony

### Requirement: Informacja o udostępnianiu
Po włączeniu udostępniania program SHALL pokazać okno z nazwą logu, adresami IP i portem oraz ostrzeżeniem, że każdy w tej sieci może pobrać log bez hasła. Dopóki log jest udostępniony, pasek stanu okna głównego MUST to pokazywać.

#### Scenario: Adres do wpisania
- **WHEN** użytkownik włącza udostępnianie na komputerze o adresie 192.168.1.20
- **THEN** okno pokazuje adres 192.168.1.20 z portem w postaci, którą można wpisać na masterze

#### Scenario: Logowanie podczas udostępniania
- **GIVEN** włączone udostępnianie i zamknięte okno z adresem
- **WHEN** użytkownik zapisuje QSO
- **THEN** QSO zostaje zapisane, a pasek stanu nadal informuje o udostępnianiu

### Requirement: Identyfikator kopii programu
Każda kopia programu SHALL ogłaszać log pod identyfikatorem złożonym z nazwy stanowiska z Ustawień i losowej części, nowej przy każdym uruchomieniu. Gdy nazwa stanowiska jest pusta, MUST być użyta nazwa komputera. Na liście logów MUST być pokazana pełna nazwa stanowiska.

#### Scenario: Dwie kopie na jednym komputerze
- **GIVEN** dwie kopie programu z tą samą nazwą stanowiska RUN1, udostępniające logi `sota.oxilog` i `zawody.oxilog`
- **WHEN** trzecia kopia pokazuje listę logów
- **THEN** na liście są dwie pozycje RUN1, każda ze swoim logiem

#### Scenario: Długa nazwa stanowiska
- **GIVEN** nazwa stanowiska z 32 polskich znaków
- **WHEN** użytkownik włącza udostępnianie
- **THEN** log jest widoczny na masterze z pełną nazwą stanowiska

#### Scenario: Pusta nazwa stanowiska
- **GIVEN** pusta nazwa stanowiska na komputerze o nazwie LAPTOP
- **WHEN** użytkownik włącza udostępnianie
- **THEN** na masterze log ma nazwę stanowiska LAPTOP

### Requirement: Lista logów w sieci
Okno „Logi w sieci” SHALL pokazywać logi udostępnione w sieci lokalnej, z nazwą stanowiska, nazwą logu i adresem, i aktualizować listę bez udziału użytkownika. Program MUST szukać logów tylko przy otwartym oknie i MUST NOT pokazywać własnego logu ani logu, z którym nie można się połączyć. Pusta lista MUST zawierać podpowiedź o tej samej sieci i wpisaniu adresu.

#### Scenario: Włączenie udostępniania na slave
- **GIVEN** otwarte okno „Logi w sieci” na masterze
- **WHEN** slave w tej samej sieci włącza udostępnianie
- **THEN** log slave pojawia się na liście bez odświeżania

#### Scenario: Wyłączenie udostępniania na slave
- **GIVEN** log slave na liście
- **WHEN** slave wyłącza udostępnianie
- **THEN** log znika z listy

#### Scenario: Zerwane połączenie laptopa
- **GIVEN** ogłoszenie logu z laptopa, który nagle stracił sieć
- **WHEN** użytkownik otwiera okno „Logi w sieci”
- **THEN** log laptopa nie jest pokazany

### Requirement: Adres wpisany ręcznie
Okno „Logi w sieci” SHALL pozwalać wpisać adres IP albo nazwę komputera z portem i połączyć się z logiem bez wykrywania. Program MUST zapamiętać lokalnie ostatni adres, z którym się połączył.

#### Scenario: Połączenie przez VPN
- **GIVEN** laptop udostępniający log, dostępny tylko przez VPN pod adresem 100.64.0.7
- **WHEN** użytkownik wpisuje ten adres z portem z okna na laptopie
- **THEN** log laptopa można pobrać i można wysłać do niego profile

#### Scenario: Niepoprawny adres
- **WHEN** użytkownik wpisuje adres bez portu
- **THEN** program wskazuje błąd w polu i się nie łączy

### Requirement: Pobranie logu
Polecenie „Pobierz log” SHALL pobrać z wybranego logu Profile QSO i QSO, zaimportować je do otwartego logu według reguł `log-sync` i pokazać raport. Pobieranie MUST działać w tle, a import MUST zacząć się dopiero po odebraniu i sprawdzeniu całości.

#### Scenario: Pobranie po aktywacji
- **GIVEN** slave z 47 QSO, których nie ma na masterze
- **WHEN** użytkownik wybiera log slave i „Pobierz log”
- **THEN** master ma 47 nowych QSO, okno Log je pokazuje, a raport podaje 47 nowych

#### Scenario: Zerwane połączenie w trakcie
- **WHEN** połączenie zostaje zerwane przed odebraniem całości
- **THEN** master się nie zmienia, a okno pokazuje błąd połączenia

#### Scenario: Zmiana logu na masterze
- **GIVEN** trwające pobieranie
- **WHEN** użytkownik otwiera na masterze inny log
- **THEN** pobrane dane nie trafiają do żadnego logu

### Requirement: Zgoda na kopie i duplikaty profili
Gdy reguły `log-sync` wymagają zgody, program SHALL pokazać jedno okno z listą profili, różnicami wartości mastera i slave oraz wyborem kontynuacji albo anulowania. Dotyczy to pobrania logu i wysyłki profili. Zamknięcie okna MUST oznaczać anulowanie.

#### Scenario: Kopia zmienionego profilu
- **GIVEN** nowe QSO na slave w profilu „SOTA SP/BZ-001”, w którym zmieniono tam lokator
- **WHEN** użytkownik pobiera log
- **THEN** okno podaje profil i oba lokatory oraz pozwala utworzyć kopię albo anulować

#### Scenario: Zamknięcie okna
- **WHEN** użytkownik zamyka okno zgody klawiszem Esc
- **THEN** żaden log się nie zmienia

### Requirement: Wysłanie profili
Polecenie „Wyślij profile…” SHALL pokazać listę Profili QSO otwartego logu z możliwością wyboru kilku i wysłać wybrane do logu slave według reguł `log-sync`. Wynik MUST podawać liczbę utworzonych i już obecnych profili, a przy niezgodności profile i różniące się pola. Slave MUST pokazać nowe profile bez ponownego otwierania logu.

#### Scenario: Profil przed aktywacją
- **WHEN** użytkownik wysyła profil „SOTA SP/BZ-001” do slave, który go nie ma
- **THEN** slave od razu ma na liście ten profil, zablokowany, a master pokazuje, że utworzono jeden profil

#### Scenario: Niezgodny profil
- **GIVEN** slave z tym profilem i innym lokatorem
- **WHEN** użytkownik go wysyła
- **THEN** master podaje profil i oba lokatory oraz radzi poprawić profil na slave albo założyć tam nowy log

### Requirement: Różne wersje programu
Program SHALL przyjmować tylko dane, które mają dokładnie pola znane tej wersji. Pole brakujące albo nieznane MUST zakończyć działanie bez zmiany logu i z prośbą o tę samą wersję programu na obu komputerach, z podaniem obu wersji. Do wydania 1.0 program MUST NOT dostosowywać danych z innych wersji.

#### Scenario: Nowsza wersja na slave
- **GIVEN** slave z nowszą wersją programu, która dodaje do QSO nowe pole
- **WHEN** użytkownik pobiera log
- **THEN** master się nie zmienia, a komunikat podaje obie wersje i prosi o tę samą wersję programu

### Requirement: Interfejs synchronizacji
Dane SHALL być przesyłane jako JSON po HTTP według opisu OpenAPI dołączonego do dokumentacji. Interfejs MUST pozwalać tylko odczytać informacje o logu, pobrać log i dodać profile. Dane MUST NOT zawierać Ustawień, haseł ani kluczy.

#### Scenario: Zgodność z opisem
- **WHEN** klient pobiera informacje o logu, cały log albo wysyła profile
- **THEN** każda odpowiedź, także błąd, jest zgodna z opisem OpenAPI

#### Scenario: Nieznane działanie
- **WHEN** klient próbuje usunąć QSO przez interfejs
- **THEN** dostaje błąd, a log się nie zmienia

#### Scenario: Strona internetowa w przeglądarce
- **GIVEN** strona internetowa otwarta na komputerze w tej samej sieci
- **WHEN** próbuje odczytać log albo dodać profil
- **THEN** przeglądarka nie udostępnia jej odpowiedzi, a profil nie zostaje dodany

### Requirement: Wpisy sieciowe synchronizacji w Dzienniku
Włączenie i wyłączenie udostępniania, pobranie logu przez inny komputer i przyjęcie profili SHALL dodać na slave wpis INFO, a dwa ostatnie MUST zawierać adres drugiego komputera. Błąd uruchomienia udostępniania MUST dodać wpis ERROR, a niedziałające wykrywanie wpis WARN. Na masterze wysłanie profili MUST dodać wpis INFO, a nieudane połączenie, pobranie albo wysłanie wpis ERROR z adresem i przyczyną. Wpisy tylko do Dziennika są po angielsku.

#### Scenario: Pobranie logu
- **GIVEN** udostępniony log z 47 QSO
- **WHEN** komputer 192.168.1.10 pobiera log
- **THEN** Dziennik slave ma wpis INFO `Log sync: log sent to 192.168.1.10: qsos=47, profiles=1`

#### Scenario: Udostępnianie
- **WHEN** użytkownik włącza, a potem wyłącza udostępnianie na porcie 51234
- **THEN** Dziennik ma wpisy INFO `Log sync: sharing started: port=51234` i `Log sync: sharing stopped`

#### Scenario: Przyjęcie profili
- **WHEN** komputer 192.168.1.10 wysyła jeden profil, którego nie ma na slave
- **THEN** Dziennik slave ma wpis INFO `Log sync: accepted profiles from 192.168.1.10` i wpis z liczbami określony w `log-sync`, a Dziennik mastera wpis INFO `Log sync: profiles sent to` z adresem slave i `created=1, already_present=0`

#### Scenario: Zerwane pobieranie
- **WHEN** połączenie z 192.168.1.20:51234 zostaje zerwane w trakcie pobierania
- **THEN** Dziennik mastera ma wpis ERROR `Log sync: downloading the log from 192.168.1.20:51234 failed:` z przyczyną

#### Scenario: Wykrywanie nie działa
- **WHEN** mDNS nie może się uruchomić, a serwer HTTP działa
- **THEN** log pozostaje udostępniony pod wpisywanym adresem, okno to wyjaśnia, a Dziennik ma wpis WARN `Log sync: discovery unavailable:` z przyczyną
