# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Parametry połączenia na karcie Radio
Karta Radio SHALL pokazywać parametry wybranego sposobu połączenia: dla `rigctld` adres, port i opcję „Wyłącz pamięć podręczną rigctld”, dla połączenia bezpośredniego model radia w jednym polu z listą modeli Hamlib i wyszukiwaniem, port szeregowy z prędkością albo adres sieciowy radia. Ustawienia MUST być zapamiętane po ponownym uruchomieniu programu.

#### Scenario: Wybór modelu radia
- **GIVEN** karta Radio z połączeniem bezpośrednim
- **WHEN** użytkownik wpisuje w polu modelu „7300”
- **THEN** lista pokazuje pasujące modele Hamlib z producentem i nazwą, a wybrany model jest zapamiętany po ponownym uruchomieniu programu

## ADDED Requirements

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
- **WHEN** użytkownik otwiera kartę Radio
- **THEN** pole pokazuje ten numer
