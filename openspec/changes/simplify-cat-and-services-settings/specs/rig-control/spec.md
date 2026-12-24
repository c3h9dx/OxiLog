# Zmiana specyfikacji

## RENAMED Requirements

- FROM: `### Requirement: Karta Radio w Ustawieniach`
- TO: `### Requirement: Karta CAT w Ustawieniach`
- FROM: `### Requirement: Parametry połączenia na karcie Radio`
- TO: `### Requirement: Parametry połączenia na karcie CAT`

## MODIFIED Requirements

### Requirement: Połączenie z radiem przez rigctld
Gdy sterowanie radiem jest włączone, program SHALL łączyć się po TCP z `rigctld` pod adresem i portem z karty CAT (domyślnie `localhost`, port 4532) i odczytywać częstotliwość oraz emisję w ustawionym odstępie (domyślnie 500 ms, od 50 do 2000 ms). Program MUST NOT uruchamiać `rigctld` sam.

#### Scenario: Połączenie przy starcie
- **GIVEN** włączone sterowanie radiem i działający `rigctld` na porcie 4532
- **WHEN** użytkownik uruchamia program
- **THEN** program łączy się z `rigctld` i odczytuje częstotliwość i emisję radia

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

## ADDED Requirements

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
