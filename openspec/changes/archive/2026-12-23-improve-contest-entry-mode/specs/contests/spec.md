# Spec Delta

## ADDED Requirements

### Requirement: Definicja bez listy emisji
Definicja zawodów MAY nie podawać dozwolonych emisji albo podawać pustą listę. Program SHALL wtedy dopuszczać każdą emisję przy zapisie QSO, w wyniku zawodów i w eksporcie Cabrillo, a przy wejściu w zawody MUST zachować emisję z New QSO. Zapis QSO bez emisji MUST pozostać niemożliwy.

#### Scenario: Zapis w dowolnej emisji
- **GIVEN** definicja bez pola emisji i aktywne zawody z tej definicji
- **WHEN** operator zapisuje poprawne QSO w CW, a potem w FT8
- **THEN** oba QSO są zapisane i liczą się do wyniku zawodów

#### Scenario: Wejście w zawody
- **GIVEN** tryb Standard z emisją RTTY w New QSO
- **WHEN** operator wchodzi w zawody, których definicja nie podaje emisji
- **THEN** New QSO zachowuje emisję RTTY

## MODIFIED Requirements

### Requirement: Zawartość definicji
Definicja zawodów SHALL określać nazwę, wartość `CONTEST_ID` ADIF, opcjonalnie dozwolone emisje, pola wymiany nadawanej i odbieranej, regułę duplikatu (raz w zawodach, na paśmie albo na paśmie w każdej emisji) i mnożniki, których lista MAY być pusta. Pole wymiany MUST być jednym z rodzajów: RST, numer łączności, tekst. Pole tekstowe MAY wskazywać pole ADIF, do którego trafia też wartość (strefa CQ lub ITU, stan, lokator, powiat). Zestaw pól MAY zależeć od kraju DXCC stacji nadającej.

#### Scenario: Wymiana zależna od kraju
- **GIVEN** definicja SP DX: stacje z Polski nadają RST i województwo, pozostałe RST i numer
- **WHEN** stacja SP9ABC pracuje z DL1ABC
- **THEN** wymiana nadawana to RST i województwo, a odbierana to RST i numer

#### Scenario: Numer i lokator w wymianie
- **GIVEN** definicja, w której każda stacja nadaje RST, numer i lokator wskazujący pole ADIF lokatora
- **WHEN** program wczytuje definicję, a operator wchodzi w te zawody
- **THEN** grupa odebrana przyjmuje wpis „015 JO90AB” jako numer 15 i lokator JO90AB
