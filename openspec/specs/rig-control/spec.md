# rig-control Specification

## Purpose

Określa sterowanie radiem (CAT) przez Hamlib `rigctld`: odczyt częstotliwości i emisji, ich wpływ na okno New QSO, przestrajanie radia z programu i stan połączenia.

## Requirements

### Requirement: Połączenie z radiem przez rigctld
Gdy sterowanie radiem jest włączone, program SHALL łączyć się po TCP z `rigctld` pod adresem i portem z karty CAT (domyślnie `localhost`, port 4532) i odczytywać częstotliwość oraz emisję w ustawionym odstępie (domyślnie 500 ms, od 50 do 2000 ms). Program MUST NOT uruchamiać `rigctld` sam.

#### Scenario: Połączenie przy starcie
- **GIVEN** włączone sterowanie radiem i działający `rigctld` na porcie 4532
- **WHEN** użytkownik uruchamia program
- **THEN** program łączy się z `rigctld` i odczytuje częstotliwość i emisję radia

### Requirement: Ponowne łączenie
Po utracie połączenia albo gdy `rigctld` nie odpowiada, program SHALL ponawiać łączenie co kilka sekund (co najwyżej co 10 s) bez komunikatów w oknach. Po odzyskaniu połączenia odczyt MUST wznowić się sam.

#### Scenario: Restart rigctld
- **GIVEN** program połączony z `rigctld`
- **WHEN** użytkownik zatrzymuje `rigctld` i po chwili uruchamia go ponownie
- **THEN** program pokazuje brak połączenia, a najpóźniej 10 s po ponownym uruchomieniu `rigctld` znów odczytuje radio

### Requirement: Stan połączenia w pasku stanu
Gdy sterowanie radiem jest włączone, pasek stanu okna głównego SHALL pokazywać stan połączenia z radiem: połączone (z częstotliwością) albo brak połączenia. Gdy sterowanie jest wyłączone, pasek stanu MUST NOT pokazywać stanu radia.

#### Scenario: Brak połączenia
- **GIVEN** włączone sterowanie radiem i niedziałający `rigctld`
- **WHEN** użytkownik patrzy na pasek stanu
- **THEN** pasek stanu informuje o braku połączenia z radiem

### Requirement: New QSO podąża za radiem
Gdy program jest połączony z radiem, każda zmiana częstotliwości albo emisji w radiu SHALL od razu ustawiać pola częstotliwości, pasma i emisji w New QSO. Pasmo MUST wynikać z częstotliwości. Zapisane QSO MUST mieć częstotliwość i emisję widoczne w polach w chwili zapisu.

#### Scenario: Zmiana pasma w radiu
- **GIVEN** program połączony z radiem ustawionym na 14 025,0 kHz CW
- **WHEN** operator przestraja radio na 7 012,5 kHz
- **THEN** New QSO pokazuje częstotliwość 7012,5 kHz i pasmo 40M bez działania w programie

### Requirement: Ręczna zmiana pól przy połączonym radiu
Przy połączonym radiu użytkownik SHALL móc zmienić częstotliwość i emisję w New QSO ręcznie, a w układzie Standard także pasmo. Ręczna wartość MUST obowiązywać do następnej zmiany odpowiedniej wartości w radiu i MUST NOT być nadpisywana przez kolejne odczyty, które nie zmieniły wartości w radiu.

#### Scenario: Wpis z innego pasma
- **GIVEN** radio na 14 025,0 kHz, połączone z programem
- **WHEN** użytkownik wpisuje w New QSO częstotliwość 3 525 kHz i zapisuje QSO
- **THEN** QSO ma częstotliwość 3 525 kHz, mimo że radio nadal stoi na 14 025,0 kHz

#### Scenario: Radio nie przyjmuje emisji
- **GIVEN** aktywne zawody SP DX i połączone radio w CW
- **WHEN** operator wybiera w New QSO emisję SSB, a radio odrzuca polecenie i nadal zgłasza CW
- **THEN** New QSO zachowuje SSB do następnej zmiany emisji w radiu

### Requirement: Emisja z radia
Program SHALL zamieniać emisję odczytaną z radia na emisję w logu: USB na USB, LSB na LSB, ogólne SSB na SSB, CW i CWR na CW, RTTY i RTTYR na RTTY, AM na AM, FM i WFM na FM. Dla emisji cyfrowych radia (PKTUSB, PKTLSB, PKTFM i podobnych) program MUST NOT zmieniać pola emisji, bo właściwą emisję (np. FT8) zna tylko program cyfrowy.

#### Scenario: Przejście na SSB
- **GIVEN** radio w CW, połączone z programem
- **WHEN** operator przełącza radio na USB
- **THEN** pole emisji w New QSO pokazuje USB

#### Scenario: Tryb cyfrowy
- **GIVEN** pole emisji ustawione ręcznie na FT8
- **WHEN** operator przełącza radio na PKTUSB
- **THEN** pole emisji nadal pokazuje FT8

#### Scenario: Radio zgłasza SSB bez określenia wstęgi
- **WHEN** radio przechodzi z LSB na ogólne SSB na tej samej częstotliwości
- **THEN** formularz pokazuje SSB i zapis QSO zachowuje SSB

### Requirement: Przestrajanie radia z programu
Program SHALL umożliwiać innym oknom ustawienie częstotliwości radia i, gdy jest znana, emisji. Dla USB i LSB polecenie MUST ustawić wskazaną wstęgę niezależnie od częstotliwości. Przy ogólnym SSB polecenie strojenia zachowuje dotychczasowy wybór według pasma. Gdy radio nie jest połączone, polecenie MUST zmieniać tylko pola New QSO.

#### Scenario: Przestrojenie przy braku połączenia
- **GIVEN** włączone sterowanie radiem i brak połączenia
- **WHEN** inne okno prosi o ustawienie częstotliwości 21 074 kHz
- **THEN** pole częstotliwości w New QSO pokazuje 21 074 kHz, a program nie zgłasza błędu

#### Scenario: Jawna wstęga przy strojeniu
- **WHEN** program otrzymuje polecenie przestrojenia połączonego radia na 7,1 MHz z emisją USB
- **THEN** ustawia USB

### Requirement: Karta CAT w Ustawieniach
Okno Ustawień SHALL mieć kartę CAT z ustawieniami: sposób sterowania (Brak, Przez rigctld albo Bezpośrednio; domyślnie Brak), parametry wybranego sposobu i odstęp odczytu. Zmiany MUST działać od razu: zmiana sposobu albo któregokolwiek parametru połączenia zrywa połączenie i łączy się według nowych ustawień. Odstęp odczytu spoza zakresu 50–2000 ms MUST być przy zatwierdzeniu pola (Enter, przejście na inną kartę, zamknięcie Ustawień albo programu) ustawiony na najmniejszą albo największą wartość, a pole MUST pokazywać zapisaną wartość.

#### Scenario: Włączenie sterowania
- **GIVEN** wyłączone sterowanie radiem i działający `rigctld`
- **WHEN** użytkownik wybiera na karcie CAT sposób „Przez rigctld”
- **THEN** program łączy się z radiem bez ponownego uruchamiania, a pasek stanu pokazuje częstotliwość radia

#### Scenario: Odstęp odczytu spoza zakresu
- **GIVEN** karta CAT
- **WHEN** użytkownik wpisuje w odstępie odczytu 10 ms (albo 5000 ms) i zatwierdza pole
- **THEN** zapisany odstęp to 50 ms (albo 2000 ms), a pole pokazuje tę wartość

### Requirement: Nadawanie CW przez radio
Gdy radio jest połączone, a emisja w New QSO to CW, program SHALL wysyłać komunikaty z klawiszy F i ESM do radia jako tekst do nadania telegrafią. Gdy radio nie jest połączone albo emisja nie jest CW, program MUST NOT wysyłać tekstu i MUST pokazać w oknie New QSO, dlaczego komunikat nie został nadany; ESM MUST nadal zapisywać QSO.

#### Scenario: Komunikat CW
- **GIVEN** połączone radio, emisja CW, tryb Run
- **WHEN** użytkownik naciska F1
- **THEN** radio nadaje telegrafią treść komunikatu F1

#### Scenario: Komunikat bez radia
- **GIVEN** brak połączenia z radiem, tryb Run, wpisany znak i odebrana wymiana
- **WHEN** użytkownik naciska Enter
- **THEN** program zapisuje QSO i pokazuje, że komunikat nie został nadany z powodu braku połączenia z radiem

### Requirement: Przerwanie nadawania
W trybie Contest Esc SHALL przerywać nadawany komunikat CW w tym samym zasięgu co pozostałe skróty zawodów (qso-entry, „Zasięg skrótów zawodów”) i MUST NOT robić przy tym nic więcej. Poza tym zasięgiem oraz gdy nic nie jest nadawane, Esc MUST działać jak dotąd: czyści pola łączności w New QSO albo zamyka okno dialogowe.

#### Scenario: Przerwanie CQ
- **GIVEN** radio nadaje komunikat F1
- **WHEN** użytkownik naciska Esc
- **THEN** radio przestaje nadawać, a pola łączności pozostają bez zmian

#### Scenario: Przerwanie z innego okna
- **GIVEN** tryb wielookienkowy, radio nadaje komunikat F1, znak DL1ABC w New QSO i aktywne okno Log
- **WHEN** użytkownik naciska Esc
- **THEN** radio przestaje nadawać, a znak DL1ABC zostaje w polu

#### Scenario: Otwarte okno dialogowe
- **GIVEN** tryb jednookienkowy, radio nadaje komunikat F1 i otwarte Ustawienia
- **WHEN** użytkownik naciska Esc
- **THEN** Ustawienia się zamykają, a radio nadaje dalej; następny Esc przerywa nadawanie

### Requirement: Szybkość CW
Program SHALL pokazywać szybkość CW w układzie Contest i pozwalać ją zmieniać klawiszami PgUp i PgDn o 2 WPM, w zakresie od 10 do 50 WPM, ustawiając ją w radiu. Szybkość MUST być zapamiętana lokalnie.

#### Scenario: Szybciej
- **GIVEN** połączone radio i szybkość 26 WPM
- **WHEN** użytkownik naciska PgUp
- **THEN** okno pokazuje 28 WPM, a radio nadaje kolejne komunikaty z szybkością 28 WPM

### Requirement: Sposób połączenia z radiem
Program SHALL łączyć się z radiem na jeden z dwóch sposobów wybranych na karcie CAT: przez `rigctld` albo bezpośrednio przez bibliotekę Hamlib. Odczyt częstotliwości i emisji, podążanie New QSO za radiem, przestrajanie radia z innych okien, nadawanie CW, stan połączenia w pasku stanu i ponowne łączenie MUST działać tak samo przy obu sposobach.

#### Scenario: Zmiana sposobu połączenia
- **GIVEN** sterowanie radiem połączone przez `rigctld`
- **WHEN** użytkownik wybiera na karcie CAT połączenie bezpośrednie z modelem i adresem radia
- **THEN** program kończy połączenie z `rigctld`, łączy się z radiem bezpośrednio bez ponownego uruchamiania, a pasek stanu pokazuje częstotliwość radia

### Requirement: Połączenie bezpośrednie przez Hamlib
Przy połączeniu bezpośrednim program SHALL otwierać radio przez bibliotekę Hamlib według ustawień karty CAT: model radia z listy modeli Hamlib oraz port szeregowy z prędkością albo adres sieciowy radia (`host:port`). Program MUST NOT wymagać uruchomionego `rigctld`.

#### Scenario: Radio sieciowe
- **GIVEN** połączenie bezpośrednie, model radia i adres `192.168.33.100:9200` ustawione na karcie CAT, radio włączone
- **WHEN** użytkownik włącza sterowanie radiem
- **THEN** program odczytuje częstotliwość i emisję radia, a `rigctld` nie jest uruchomiony

#### Scenario: Radio na porcie szeregowym
- **GIVEN** połączenie bezpośrednie, model radia, port szeregowy i prędkość ustawione na karcie CAT
- **WHEN** użytkownik włącza sterowanie radiem
- **THEN** program odczytuje częstotliwość i emisję radia

#### Scenario: Radio wyłączone
- **GIVEN** połączenie bezpośrednie i wyłączone radio
- **WHEN** użytkownik włącza sterowanie radiem
- **THEN** pasek stanu pokazuje brak połączenia, a program ponawia łączenie i odczytuje radio po jego włączeniu

### Requirement: Świeży odczyt radia
Przy połączeniu bezpośrednim każdy odczyt SHALL pytać radio, bez wartości zapamiętanych wcześniej przez Hamlib, tak że zmiana częstotliwości w radiu jest widoczna w New QSO najpóźniej po jednym odstępie odczytu. Przy połączeniu przez `rigctld` program MUST wyłączać pamięć podręczną `rigctld` tylko wtedy, gdy użytkownik włączył to na karcie CAT (domyślnie nie), bo ustawienie dotyczy wszystkich programów podłączonych do tego `rigctld`.

#### Scenario: Kręcenie gałką przy połączeniu bezpośrednim
- **GIVEN** połączenie bezpośrednie, odstęp odczytu 50 ms
- **WHEN** operator przestraja radio gałką
- **THEN** pole częstotliwości w New QSO zmienia się przy każdym odczycie, z opóźnieniem nie większym niż odstęp odczytu i czas odpowiedzi radia

#### Scenario: Pamięć podręczna rigctld wyłączona na prośbę użytkownika
- **GIVEN** połączenie przez `rigctld` z pamięcią podręczną 1000 ms i włączona opcja „Wyłącz pamięć podręczną rigctld”
- **WHEN** program łączy się z `rigctld`
- **THEN** kolejne odczyty pytają radio, a zmiana częstotliwości w radiu jest widoczna w New QSO po jednym odstępie odczytu

#### Scenario: Domyślnie bez zmian w rigctld
- **GIVEN** połączenie przez `rigctld` i wyłączona opcja „Wyłącz pamięć podręczną rigctld”
- **WHEN** program łączy się z `rigctld`
- **THEN** program nie zmienia ustawień `rigctld`

### Requirement: Brak biblioteki Hamlib
Gdy biblioteki Hamlib nie da się załadować, program SHALL działać dalej, a karta CAT MUST pokazywać, że połączenie bezpośrednie jest niedostępne i dlaczego. Połączenie przez `rigctld` MUST działać bez biblioteki Hamlib.

#### Scenario: Program bez Hamlib
- **GIVEN** system bez biblioteki Hamlib i wersja programu bez dołączonej biblioteki
- **WHEN** użytkownik otwiera kartę CAT
- **THEN** połączenie bezpośrednie jest niedostępne z informacją o braku biblioteki, a połączenie przez `rigctld` można włączyć jak dotąd

### Requirement: Parametry połączenia na karcie CAT
Karta CAT SHALL pokazywać parametry wybranego sposobu połączenia: dla `rigctld` adres, port i opcję „Wyłącz pamięć podręczną rigctld”, dla połączenia bezpośredniego model radia w jednym polu z listą modeli Hamlib i wyszukiwaniem, port szeregowy z prędkością albo adres sieciowy radia. Ustawienia MUST być zapamiętane po ponownym uruchomieniu programu.

#### Scenario: Wybór modelu radia
- **GIVEN** karta CAT z połączeniem bezpośrednim
- **WHEN** użytkownik wpisuje w polu modelu „7300”
- **THEN** lista pokazuje pasujące modele Hamlib z producentem i nazwą, a wybrany model jest zapamiętany po ponownym uruchomieniu programu

### Requirement: Wpisy Dziennika połączenia bezpośredniego
Program SHALL zapisywać w Dzienniku programu zdarzenia połączenia bezpośredniego tak jak przy `rigctld`, z opisem radia `Hamlib <producent> <model> (<numer>) <urządzenie>` zamiast adresu `rigctld`: włączenie sterowania i połączenie jako INFO (`Radio control enabled (Hamlib …)`, `Connected to the radio (Hamlib …)`), nieudane połączenie i utratę połączenia jako WARN (`Cannot connect to the radio (Hamlib …); retrying`, `Lost connection to the radio (Hamlib …); retrying`). Załadowanie biblioteki MUST być wpisem INFO `Hamlib library loaded: <wersja> (<ścieżka>)`, a niedostępna biblioteka przy wybranym połączeniu bezpośrednim wpisem WARN z tym samym, przetłumaczonym opisem, który pokazuje karta CAT. Wyłączenie pamięci podręcznej `rigctld` MUST być wpisem INFO `rigctld cache disabled`, a odrzucenie polecenia przez `rigctld` wpisem WARN `rigctld rejected \set_cache 0`. Ponowienia bez zmiany stanu MUST NOT dodawać wpisów.

#### Scenario: Połączenie bezpośrednie w Dzienniku
- **GIVEN** połączenie bezpośrednie z modelem Dummy
- **WHEN** użytkownik włącza sterowanie radiem
- **THEN** Dziennik ma wpisy INFO `Radio control enabled (Hamlib Hamlib Dummy (1) …)` i `Connected to the radio (Hamlib Hamlib Dummy (1) …)`, a kolejne odczyty nie dodają wpisów

#### Scenario: Biblioteka niedostępna w Dzienniku
- **GIVEN** połączenie bezpośrednie wybrane i brak biblioteki Hamlib
- **WHEN** program próbuje się połączyć
- **THEN** Dziennik ma jeden wpis WARN z opisem braku biblioteki

### Requirement: Emisja radia z listy w New QSO
Wybór emisji z listy w układzie Contest SHALL przestawiać połączone radio na tę emisję bez zmiany częstotliwości, według zasad przestrajania radia z programu. Dla ogólnego SSB wstęga MUST wynikać z częstotliwości radia. Gdy radio pracuje już w wybranej emisji, także w dowolnej wstędze przy wyborze SSB, program MUST NOT wysyłać polecenia. Bez połączonego radia wybór MUST zmieniać tylko New QSO, bez błędu.

#### Scenario: Przejście na SSB
- **GIVEN** aktywne zawody SP DX, połączone radio na 7 012,5 kHz w CW
- **WHEN** operator wybiera w New QSO emisję SSB
- **THEN** radio przechodzi na LSB i zostaje na 7 012,5 kHz, a po jego odczycie New QSO pokazuje LSB

#### Scenario: Radio już w wybranej emisji
- **GIVEN** aktywne zawody SP DX, połączone radio na 14 200 kHz w LSB
- **WHEN** operator wybiera w New QSO emisję SSB
- **THEN** radio pozostaje w LSB

#### Scenario: Emisja cyfrowa
- **GIVEN** aktywne zawody PGA-DIGI, połączone radio w LSB
- **WHEN** operator wybiera w New QSO emisję PSK
- **THEN** radio dostaje emisję PKTUSB, a New QSO nadal pokazuje PSK

#### Scenario: Wybór bez radia
- **GIVEN** aktywne zawody SP DX i brak połączenia z radiem
- **WHEN** operator wybiera w New QSO emisję SSB
- **THEN** New QSO pokazuje SSB, a program nie zgłasza błędu

### Requirement: Pole modelu radia
Pole modelu SHALL pokazywać wybrany model, a po kliknięciu rozwijać przewijaną listę wszystkich modeli Hamlib. Wpisywany tekst MUST zawężać listę do modeli, które zawierają każdy jego fragment w producencie, nazwie albo numerze, bez względu na wielkość liter i znaki takie jak myślnik. Wybór MUST być możliwy myszą i klawiaturą. Zamknięcie listy bez wyboru MUST NOT zmieniać modelu.

#### Scenario: Cała lista
- **WHEN** użytkownik klika pole modelu i nic nie wpisuje
- **THEN** może przewinąć listę do każdego modelu Hamlib

#### Scenario: Różny zapis
- **WHEN** użytkownik wpisuje „icom 7300”, „ic-7300” albo „IC7300”
- **THEN** na liście jest za każdym razem Icom IC-7300

#### Scenario: Wybór klawiaturą
- **GIVEN** lista zawężona do kilku modeli
- **WHEN** użytkownik wybiera model strzałkami i zatwierdza klawiszem Enter
- **THEN** pole pokazuje ten model, a lista jest zamknięta

#### Scenario: Rezygnacja z wyboru
- **GIVEN** wybrany model Icom IC-7300 i otwarta lista z wpisanym „yaesu”
- **WHEN** użytkownik naciska Esc
- **THEN** lista się zamyka, Ustawienia pozostają otwarte, a pole nadal pokazuje Icom IC-7300

#### Scenario: Brak wyników
- **WHEN** użytkownik wpisuje tekst, który nie pasuje do żadnego modelu
- **THEN** karta informuje, że nie ma pasujących modeli, a wybrany model się nie zmienia

#### Scenario: Model nieznany bibliotece
- **GIVEN** zapisany numer modelu, którego nie ma w używanej wersji Hamlib
- **WHEN** użytkownik otwiera kartę CAT
- **THEN** pole pokazuje ten numer

### Requirement: Biblioteka Hamlib dołączona do programu
Program w paczce i w artefakcie z budowania SHALL mieć własną bibliotekę Hamlib, tak że połączenie bezpośrednie działa bez instalowania Hamlib w systemie:
- na macOS paczka `.app`, także jako artefakt budowania;
- na Windows instalator `.msi` i archiwum `.zip` z budowania;
- na Linuksie AppImage, także jako artefakt budowania.

Wpis INFO `Hamlib library loaded: <wersja> (<ścieżka>)` MUST podawać ścieżkę biblioteki, którą program faktycznie załadował.

#### Scenario: Windows z instalatora
- **GIVEN** Windows bez zainstalowanej Hamlib i OxiLog zainstalowany z `.msi`
- **WHEN** użytkownik wybiera na karcie CAT połączenie bezpośrednie z modelem Dummy i włącza sterowanie radiem
- **THEN** program łączy się z radiem, a Dziennik ma wpis INFO `Hamlib library loaded: Hamlib 4.7.2 (…\libhamlib-4.dll)` ze ścieżką w katalogu programu

#### Scenario: Linux z AppImage
- **GIVEN** Linux z systemową Hamlib 4.3.1 (Ubuntu 22.04) albo bez Hamlib, OxiLog uruchomiony z AppImage
- **WHEN** użytkownik wybiera połączenie bezpośrednie z modelem Dummy i włącza sterowanie radiem
- **THEN** program łączy się z radiem przez Hamlib dołączoną do AppImage, a wpis `Hamlib library loaded` podaje jej ścieżkę wewnątrz AppImage

### Requirement: Kolejność szukania biblioteki Hamlib
Program SHALL używać biblioteki dołączonej do programu przed biblioteką systemową. Gdy dołączonej nie ma, MUST szukać biblioteki systemowej. Zmienna środowiska `OXILOG_HAMLIB` MUST wskazywać jedyną ścieżkę, z której program ładuje bibliotekę.

#### Scenario: Program bez dołączonej biblioteki
- **GIVEN** program uruchomiony bez dołączonej biblioteki (np. `cargo run`) na Linuksie z systemową Hamlib 4.5 lub nowszą
- **WHEN** użytkownik otwiera kartę CAT
- **THEN** połączenie bezpośrednie jest dostępne, a wpis `Hamlib library loaded` podaje bibliotekę systemową

#### Scenario: Za stara biblioteka systemowa
- **GIVEN** program bez dołączonej biblioteki na systemie z Hamlib 4.3.1
- **WHEN** użytkownik otwiera kartę CAT
- **THEN** połączenie bezpośrednie jest niedostępne z opisem, że Hamlib 4.3.1 jest za stara i potrzebna jest 4.5 lub nowsza

### Requirement: Podpowiedź portów szeregowych
Karta CAT SHALL podpowiadać przy połączeniu bezpośrednim porty szeregowe dostępne w systemie, w postaci, którą przyjmuje Hamlib na danym systemie:
- na Windows nazwy `COM` (np. `COM3`);
- na Linuksie `/dev/ttyUSB*`, `/dev/ttyACM*` i stałe nazwy z `/dev/serial/by-id`;
- na macOS `/dev/cu.*`.

Przykład w pustym polu „Port albo adres” MUST pasować do systemu. Odświeżenie listy MUST pokazywać porty podłączone po otwarciu karty.

#### Scenario: Port USB na Windows
- **GIVEN** Windows z radiem podłączonym przez USB jako `COM5`
- **WHEN** użytkownik otwiera kartę CAT z połączeniem bezpośrednim
- **THEN** podpowiedź portów zawiera `COM5`, a jego wybór wpisuje `COM5` w pole „Port albo adres”

#### Scenario: Stała nazwa portu na Linuksie
- **GIVEN** Linux z interfejsem USB widocznym jako `/dev/ttyUSB0` i `/dev/serial/by-id/usb-Silicon_Labs_CP2102-if00-port0`
- **WHEN** użytkownik otwiera kartę CAT z połączeniem bezpośrednim
- **THEN** podpowiedź portów zawiera obie nazwy

#### Scenario: Port podłączony później
- **GIVEN** otwarta karta CAT bez podłączonego radia
- **WHEN** użytkownik podłącza radio przez USB i odświeża listę portów
- **THEN** podpowiedź zawiera nowy port

### Requirement: Sposób sterowania Brak
Wybór sposobu sterowania SHALL być jedynym włącznikiem radia: „Brak” wyłącza sterowanie i zwalnia radio, a każdy inny sposób je włącza. Przy „Brak” karta CAT MUST NOT pokazywać parametrów połączenia. Parametry obu sposobów MUST być zachowane po wyborze „Brak”.

#### Scenario: Wyłączenie sterowania
- **GIVEN** radio połączone przez `rigctld`
- **WHEN** użytkownik wybiera na karcie CAT „Brak”
- **THEN** program rozłącza się, pasek stanu nie pokazuje stanu radia, karta nie pokazuje parametrów połączenia, a Dziennik ma wpis INFO `Radio control disabled`

#### Scenario: Powrót do poprzedniego sposobu
- **GIVEN** zapisany adres `rigctld` 192.168.1.5 i wybrany sposób „Brak”
- **WHEN** użytkownik wybiera „Przez rigctld”
- **THEN** karta pokazuje adres 192.168.1.5, a program łączy się z nim

### Requirement: Połączenie bezpośrednie bez modelu
Przy sposobie „Bezpośrednio” bez wybranego modelu program MUST NOT próbować połączenia ani dodawać wpisów WARN o nieudanym połączeniu. Karta CAT SHALL prosić o wybór modelu.

#### Scenario: Pierwszy wybór sposobu
- **GIVEN** dostępna biblioteka Hamlib i niewybrany model radia
- **WHEN** użytkownik wybiera „Bezpośrednio”, a potem model
- **THEN** przed wyborem modelu karta o niego prosi i program się nie łączy, a po wyborze próbuje się połączyć
