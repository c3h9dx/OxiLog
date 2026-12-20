# Spec Delta

## ADDED Requirements

### Requirement: Zakres własnych QTH w VUCC
Widok VUCC SHALL pokazywać własne pozycje pogrupowane według profilu i efektywnego lokatora własnego oraz pozwalać wybrać jedną albo kilka z nich. Operator SHALL móc poświadczyć zgodność wybranych pozycji z limitem: 200 km między każdą parą lokalizacji dla 50–1296 MHz i Satellite oraz okrąg o średnicy 300 m od 2,3 GHz. Wynik kategorii bez poświadczenia MUST pozostać oznaczony jako wstępny. Zmiana wybranych pozycji albo ich wartości MUST unieważnić poświadczenie.

#### Scenario: Przekroczony limit odległości
- **GIVEN** dwa własne QTH oddalone o 250 km
- **WHEN** operator przegląda wspólny wynik dla tych QTH na 6 m
- **THEN** wspólny wynik może być pokazany jako wstępny
- **AND** operator może przeglądać postęp obu QTH osobno

#### Scenario: Poświadczony zakres
- **GIVEN** operator wybrał jedno QTH i poświadczył limit 200 km
- **WHEN** operator przegląda wynik na 2 m
- **THEN** wynik na 2 m obejmuje tylko QSO z tego QTH i nie jest oznaczony jako wstępny

#### Scenario: Zmiana wybranych pozycji
- **GIVEN** operator poświadczył limit dla jednego QTH
- **WHEN** operator dodaje do wyboru drugie QTH
- **THEN** poświadczenie znika, a wynik jest znów oznaczony jako wstępny

### Requirement: Dane kwalifikacji VUCC w Edycji QSO
Edycja QSO SHALL pozwalać ustawić propagację, pasmo odbioru, lokatory graniczne korespondenta oraz oznaczenia stacji w powietrzu i łączności laserowej. Wartości MUST być zapisane jako pola ADIF QSO (`PROP_MODE`, `BAND_RX`, `VUCC_GRIDS`, `APP_OXILOG_AIRBORNE`, `APP_OXILOG_LASER`) i zachowane w eksporcie ADIF. Niepoprawna lista graniczna MUST zablokować zapis z komunikatem błędu.

#### Scenario: Oznaczenie łączności satelitarnej
- **GIVEN** QSO na 2 m zapisane bez propagacji
- **WHEN** operator ustawia w Edycji QSO propagację SAT i zapisuje
- **THEN** QSO liczy się w VUCC w kategorii Satellite, a eksport ADIF zawiera `PROP_MODE` SAT

#### Scenario: Niesąsiadujące pola
- **WHEN** operator wpisuje lokatory graniczne JO90,JO92 i zapisuje
- **THEN** zapis jest zablokowany, a Edycja QSO pokazuje błąd listy granicznej
