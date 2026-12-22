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
Eksporter SHALL użyć definicji Cabrillo dla wybranych zawodów, w tym właściwego identyfikatora CONTEST, dozwolonych kategorii, nagłówków i kolumn QSO. Plik MUST zaczynać się od START-OF-LOG z wersją z definicji, domyślnie 3.0, i kończyć END-OF-LOG:. Wiersze QSO MUST zawierać czas UTC i wartości w formacie organizatora. Definicja MAY podać oznaczenia emisji innych niż CW i SSB; emisja bez oznaczenia MUST zatrzymać zapis ze wskazaniem QSO.

#### Scenario: Zapis zgłoszenia
- **WHEN** operator zapisuje poprawne zgłoszenie
- **THEN** plik zawiera znak, wybraną kategorię, wymagane nagłówki i po jednym wierszu na każde QSO profilu w kolejności chronologicznej, z właściwą częstotliwością, emisją i znakami obu stacji

#### Scenario: Zgłoszenie PGA-TEST
- **WHEN** SP2FAP zapisuje zgłoszenie PGA-TEST w kategorii SO-CW
- **THEN** plik zaczyna się kolejno od `START-OF-LOG: 2.0`, `CONTEST: PGA-TEST` i `CALLSIGN: SP2FAP`, zawiera `CATEGORY: SO-CW` i nie zawiera nagłówków `CATEGORY-…`

#### Scenario: Emisje cyfrowe w PGA-DIGI
- **GIVEN** profil PGA-DIGI z jednym QSO na RTTY i jednym na PSK63
- **WHEN** operator zapisuje zgłoszenie
- **THEN** oba wiersze QSO mają emisję RY

#### Scenario: Emisja bez oznaczenia
- **GIVEN** definicja dopuszcza FT8, ale nie podaje jej oznaczenia w Cabrillo
- **WHEN** operator zapisuje zgłoszenie z QSO na FT8
- **THEN** program wskazuje emisję w tej łączności i nie zapisuje pliku

### Requirement: Składanie wymiany
Eksporter MUST osobno odtworzyć wymianę nadaną z RST_SENT, STX i STX_STRING oraz odebraną z RST_RCVD, SRX i SRX_STRING. Role obu stacji i definicja zawodów SHALL wyznaczać wymagane składniki, kolejność i format. Składniki MUST być oddzielone odstępem, a w zawodach z grupą pisaną łącznie połączone bez odstępu. Eksporter MUST używać zapisanych numerów także przy lukach w numeracji.

#### Scenario: Wymiana asymetryczna SP DX
- **WHEN** stacja polska nadała województwo F i odebrała numer 17, a w innym zgłoszeniu stacja zagraniczna nadała numer 23 i odebrała województwo B
- **THEN** pierwszy plik wykorzystuje STX_STRING i SRX, drugi STX i SRX_STRING, a oba umieszczają raporty po właściwych stronach

#### Scenario: Numer i tekst w tej samej grupie
- **WHEN** definicja przewiduje nadany tekst przed numerem i odebrany numer przed tekstem
- **THEN** wiersz zawiera każdy składnik dokładnie raz w kolejności danej strony, z dopełnieniem numeru tylko według szablonu zawodów

#### Scenario: Grupa pisana łącznie
- **GIVEN** profil PGA-TEST stacji SP2FAP z gminy EL09
- **WHEN** operator eksportuje QSO z numerem nadanym 1 i odebranym 4 oraz kodem KS01 od SP8OOB
- **THEN** wiersz zawiera grupy `001EL09` i `004KS01` bez odstępu wewnątrz grupy

#### Scenario: Grupa stacji zagranicznej w PGA-TEST
- **WHEN** operator eksportuje QSO z DL8UAA z odebranym numerem 31
- **THEN** grupa odebrana w wierszu to `031`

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

### Requirement: Zgłoszenia REF i UBA DX
Zgłoszenie SHALL mieć wersję 3.0 i nagłówek CONTEST równy `REF-CW`, `REF-SSB`, `UBA-DX-CW` albo `UBA-DX-SSB`. REF MUST wymagać nagłówków NAME i LOCATION, a UBA DX nagłówków NAME i EMAIL. Kategorie stacji belgijskich z jednym operatorem poza QRP MUST wymagać `CATEGORY-TIME` 6, 12 albo 24 godziny, a kategorie pozostałych stacji MUST NOT go zawierać. W UBA DX numer i sekcja MUST być oddzielone odstępem.

#### Scenario: Zgłoszenie REF CW
- **WHEN** operator eksportuje QSO z przykładu organizatora w kategorii z jednym operatorem i LOCATION równym DX
- **THEN** nagłówki `CATEGORY-…` i pola wierszy QSO są takie jak w przykładzie organizatora dla Cabrillo 3.0

#### Scenario: Zgłoszenie UBA DX CW
- **WHEN** ON9TT eksportuje QSO z przykładu w regulaminie w kategorii 12-godzinnej
- **THEN** plik zawiera `CATEGORY-TIME: 12-HOURS`, a wiersze QSO mają grupy takie jak w regulaminie, np. `001 ACC` i `012`

#### Scenario: Brak adresu e-mail w UBA DX
- **WHEN** operator zapisuje zgłoszenie UBA DX bez EMAIL
- **THEN** program wskazuje pole EMAIL, nie zapisuje pliku i zapisuje w Dzienniku wpis WARN z tą samą treścią
