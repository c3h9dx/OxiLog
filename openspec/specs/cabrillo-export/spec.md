# cabrillo-export Specification

## Purpose

Operator przygotowuje z wybranego profilu QSO lokalny plik zgłoszenia odpowiadający formatowi i kategorii konkretnych zawodów.

## Requirements

### Requirement: Wybór zgłoszenia
Polecenie Contest → Eksportuj Cabrillo… SHALL otwierać okno wyboru profilu w otwartym logu. Program MUST ustalić zawody z profilu, pokazać liczbę jego QSO i zebrać kategorię oraz dane nagłówka wymagane przez organizatora. Zmiana profilu MUST odświeżyć formularz i walidację.

#### Scenario: Dwa profile tych samych zawodów
- **WHEN** operator wybiera drugi profil przy aktywnym pierwszym i przefiltrowanej tabeli logu
- **THEN** zakres obejmuje wszystkie QSO powiązane z drugim profilem, a dane stacji pochodzą z wybranego zgłoszenia

#### Scenario: Brak danych do zgłoszenia
- **WHEN** profil nie zawiera QSO lub zawody nie mają obsługiwanej definicji Cabrillo
- **THEN** okno wyjaśnia przyczynę niedostępności zapisu i pozwala wybrać inny profil

#### Scenario: Kategoria wymaga dodatkowego pola
- **WHEN** operator wybiera kategorię wymagającą dodatkowej deklaracji
- **THEN** okno wskazuje brakujące pole, umożliwia jego uzupełnienie i sprawdza poprawność kombinacji kategorii przed zapisem

### Requirement: Format organizatora
Eksporter SHALL użyć definicji Cabrillo dla wybranych zawodów, w tym właściwego identyfikatora CONTEST, dozwolonych kategorii, nagłówków i kolumn QSO. Plik MUST zaczynać się od START-OF-LOG: 3.0 i kończyć END-OF-LOG:. Wiersze QSO MUST zawierać czas UTC i wartości w formacie organizatora.

#### Scenario: Zapis zgłoszenia
- **WHEN** operator zapisuje poprawne zgłoszenie
- **THEN** plik zawiera znak, wybraną kategorię, wymagane nagłówki i po jednym wierszu na każde QSO profilu w kolejności chronologicznej, z właściwą częstotliwością, emisją i znakami obu stacji

### Requirement: Składanie wymiany
Eksporter MUST osobno odtworzyć wymianę nadaną z RST_SENT, STX i STX_STRING oraz odebraną z RST_RCVD, SRX i SRX_STRING. Role obu stacji i definicja zawodów SHALL wyznaczać wymagane składniki, kolejność i format. Eksporter MUST używać zapisanych numerów także przy lukach w numeracji.

#### Scenario: Wymiana asymetryczna SP DX
- **WHEN** stacja polska nadała województwo F i odebrała numer 17, a w innym zgłoszeniu stacja zagraniczna nadała numer 23 i odebrała województwo B
- **THEN** pierwszy plik wykorzystuje STX_STRING i SRX, drugi STX i SRX_STRING, a oba umieszczają raporty po właściwych stronach

#### Scenario: Numer i tekst w tej samej grupie
- **WHEN** definicja przewiduje nadany tekst przed numerem i odebrany numer przed tekstem
- **THEN** wiersz zawiera każdy składnik dokładnie raz w kolejności danej strony, z dopełnieniem numeru tylko według szablonu zawodów

### Requirement: Walidacja i zapis
Program MUST zweryfikować całe zgłoszenie przed zastąpieniem pliku. Błąd nagłówka MUST wskazywać pole, a błąd QSO znak, czas i wadliwy składnik. Anulowanie lub błąd MUST zachować dotychczasową zawartość pliku docelowego i dane logu.

#### Scenario: Brakuje odebranego numeru
- **WHEN** wymagana jest liczba w SRX, pole jest puste, a SRX_STRING zawiera tekst
- **THEN** program wskazuje brak odebranego numeru w danej łączności i nie zapisuje częściowego zgłoszenia

#### Scenario: Dziennik eksportu
- **WHEN** zgłoszenie zapisano, zatrzymano przy walidacji lub zapis nie powiódł się
- **THEN** Dziennik rejestruje odpowiednio INFO z zawodami i liczbą QSO, WARN z przyczyną walidacji lub ERROR z błędem zapisu, bez danych kontaktowych uczestnika

#### Scenario: Zakres zgłoszenia
- **WHEN** operator wybiera kategorię
- **THEN** dostępne są kategorie dla własnych QSO, w tym CHECKLOG; zgłoszenia nasłuchowe SWL są poza zakresem
