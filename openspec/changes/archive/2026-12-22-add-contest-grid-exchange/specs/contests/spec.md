# Spec Delta

## MODIFIED Requirements

### Requirement: Zawartość definicji
Definicja zawodów SHALL określać nazwę, wartość `CONTEST_ID` ADIF, dozwolone emisje, pola wymiany nadawanej i odbieranej, regułę duplikatu (raz w zawodach, raz na paśmie albo raz na paśmie w każdej emisji) i mnożniki. Pole wymiany MUST być jednym z rodzajów: RST, numer łączności, tekst. Pole tekstowe MAY wskazywać pole ADIF, do którego trafia też jego wartość (strefa CQ, strefa ITU, stan, lokator). Zestaw pól MAY zależeć od kraju DXCC stacji nadającej.

#### Scenario: Wymiana zależna od kraju
- **GIVEN** definicja SP DX: stacje z Polski nadają RST i województwo, pozostałe RST i numer
- **WHEN** stacja SP9ABC pracuje z DL1ABC
- **THEN** wymiana nadawana to RST i województwo, a odbierana to RST i numer

#### Scenario: Numer i lokator w wymianie
- **GIVEN** definicja, w której każda stacja nadaje RST, numer i lokator wskazujący pole ADIF lokatora
- **WHEN** program wczytuje definicję, a operator wchodzi w te zawody
- **THEN** grupa odebrana przyjmuje wpis „015 JO90AB” jako numer 15 i lokator JO90AB

## ADDED Requirements

### Requirement: Poprawność lokatora w wymianie
Definicja MAY określać, że pole wymiany jest lokatorem. Takie pole SHALL przyjmować wyłącznie poprawny lokator Maidenhead z 4, 6 albo 8 znakami, bez względu na wielkość liter. Pole wskazujące pole ADIF lokatora MUST być sprawdzane tak samo, także bez osobnej reguły. Niepoprawny lokator MUST wstrzymać zapis QSO ze wskazaniem grupy i składnika.

#### Scenario: Lokator małymi literami
- **GIVEN** aktywne zawody z numerem i lokatorem w wymianie
- **WHEN** operator zapisuje QSO z odebraną grupą „015 jo90ab”
- **THEN** QSO zostaje zapisane z odebranym lokatorem JO90AB

#### Scenario: Litera O zamiast zera
- **GIVEN** aktywne zawody z numerem i lokatorem w wymianie
- **WHEN** operator próbuje zapisać QSO z odebraną grupą „015 JO9O”
- **THEN** program nie zapisuje QSO, zachowuje wpis i wskazuje niepoprawny lokator w grupie odebranej

#### Scenario: Lokator dwuznakowy
- **GIVEN** aktywne zawody z numerem i lokatorem w wymianie
- **WHEN** operator próbuje zapisać QSO z odebraną grupą „015 JO”
- **THEN** program nie zapisuje QSO i wskazuje niepoprawny lokator w grupie odebranej
