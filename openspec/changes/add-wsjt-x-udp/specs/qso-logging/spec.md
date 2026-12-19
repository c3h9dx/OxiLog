# Delta specyfikacji

## ADDED Requirements

### Requirement: Zapis QSO z LoggedADIF
HLog SHALL zapisać poprawny rekord z `LoggedADIF` w logu otwartym w chwili przyjęcia komunikatu, z czasem rozpoczęcia QSO w UTC z ADIF. Profil MUST być tym, który był aktywny przy przyjęciu komunikatu, albo `NULL` przy braku aktywnego profilu. Dane stacji z ADIF MUST być zapisane jako wartości QSO, a pominięte pola mogą być dziedziczone z powiązanego profilu.

#### Scenario: Zapis z aktywnym profilem
- **GIVEN** otwarty log i aktywny Profil QSO „Dom”
- **WHEN** WSJT-X przesyła `LoggedADIF` z poprawnym QSO FT8, którego czas różni się od czasu odbioru
- **THEN** QSO pojawia się w Logu z profilem „Dom” i czasem z ADIF

#### Scenario: Zapis bez aktywnego profilu
- **GIVEN** otwarty log bez aktywnego profilu
- **WHEN** WSJT-X przesyła poprawne `LoggedADIF` z własnym znakiem i lokatorem
- **THEN** QSO otrzymuje `profile_id = NULL` i zachowuje znak stacji oraz lokator z ADIF

### Requirement: Ochrona zapisu przed powtórzeniem komunikatu
Program MUST zapisać co najwyżej jedno QSO po retransmisji tego samego rekordu `LoggedADIF` w danym logu. Program MUST odrzucić rekord z niepoprawnymi danymi wymaganymi do zapisu oraz poinformować, gdy w chwili przyjęcia komunikatu log jest zamknięty.

#### Scenario: Ponownie odebrany rekord
- **GIVEN** to samo QSO z `LoggedADIF` zapisano wcześniej
- **WHEN** WSJT-X ponownie wysyła ten rekord
- **THEN** liczba QSO w logu się nie zwiększa

#### Scenario: Brak otwartego logu
- **WHEN** HLog odbiera `LoggedADIF` przy zamkniętym logu
- **THEN** pokazuje informację o braku logu, a późniejsze otwarcie logu nie zapisuje tego QSO
