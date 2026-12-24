# Spec Delta

## MODIFIED Requirements

### Requirement: Otwieranie ostatnio używanego logu przy starcie
Przy uruchomieniu program SHALL otworzyć log, z którym ta kopia programu pracowała ostatnio, z pliku albo z bazy PostgreSQL. Log PostgreSQL przy niedostępnym serwerze MUST otworzyć się offline, gdy na tym komputerze jest jego kopia. Jeśli tego logu nie da się otworzyć albo żaden log nie był jeszcze używany, program MUST pokazać ekran wyboru logu z informacją o przyczynie.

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
- **GIVEN** ostatnio używany log w bazie PostgreSQL, której serwer nie odpowiada, i brak jego lokalnej kopii
- **WHEN** użytkownik uruchamia program
- **THEN** program pokazuje ekran wyboru logu z przyczyną, a log można otworzyć ponownie bez wpisywania danych połączenia

### Requirement: Utrata połączenia z bazą
Po utracie połączenia log SHALL pozostać otwarty w trybie offline. Nieudane działanie inne niż zapis nowego QSO MUST pokazać błąd i zachować wpisane dane. Po powrocie połączenia działanie MUST dać się powtórzyć bez ponownego otwierania logu.

#### Scenario: Powrót sieci
- **GIVEN** nieudany z braku sieci zapis edycji QSO i nadal otwarte okno edycji
- **WHEN** sieć wraca, a użytkownik zapisuje jeszcze raz
- **THEN** zmiana jest zapisana bez ponownego otwierania logu

### Requirement: Niepewny wynik zapisu QSO
Gdy połączenie zostanie utracone po wysłaniu nowego QSO, a przed odpowiedzią, program SHALL zachować to QSO w buforze i wysłać je ponownie po powrocie połączenia, co MUST NOT utworzyć drugiego. Operator MUST NOT musieć sprawdzać logu ani zapisywać QSO jeszcze raz.

#### Scenario: Zgubiona odpowiedź
- **GIVEN** serwer zapisał QSO z DL1ABC, a odpowiedź nie dotarła z powodu zerwanego połączenia
- **WHEN** połączenie wraca
- **THEN** log ma jedno QSO z DL1ABC

#### Scenario: Ponowienie nieudane
- **GIVEN** połączenie zerwane w trakcie zapisu i serwer nadal niedostępny
- **WHEN** kolejne próby połączenia się nie udają
- **THEN** QSO pozostaje w buforze, a New QSO jest gotowe na następne

### Requirement: Kilka kopii programu na jednym logu PostgreSQL
Kilka kopii programu SHALL móc jednocześnie pracować na jednym logu PostgreSQL i widzieć swoje zmiany na żywo. Przy równoczesnej edycji tego samego rekordu MAY obowiązywać ostatni zapis, a proponowane numery łączności w różnych kopiach MAY się powtórzyć.

#### Scenario: QSO z drugiego komputera
- **GIVEN** dwie kopie programu z otwartym tym samym logiem i działającym połączeniem
- **WHEN** pierwsza kopia zapisuje QSO
- **THEN** druga kopia pokazuje to QSO bez ponownego otwierania logu

#### Scenario: Zapisy w tej samej chwili
- **GIVEN** dwie kopie programu z otwartym tym samym logiem
- **WHEN** obie zapisują w tej samej chwili różne QSO
- **THEN** log ma oba QSO
