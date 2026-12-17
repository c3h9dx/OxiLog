# Spec Delta

## ADDED Requirements

### Requirement: Lokator korespondenta
QSO SHALL móc zawierać lokator korespondenta (odpowiednik pola `GRIDSQUARE` w ADIF). Pole MAY być puste. Wartość niepusta MUST być lokatorem Maidenhead o długości 2, 4, 6 albo 8 znaków i MUST być zapisywana wielkimi literami.

#### Scenario: Zapis lokatora korespondenta
- **WHEN** użytkownik zapisuje QSO z lokatorem korespondenta jo90ab
- **THEN** QSO ma lokator korespondenta JO90AB

#### Scenario: Niepoprawny lokator
- **WHEN** użytkownik próbuje zapisać QSO z lokatorem korespondenta JO9
- **THEN** program odmawia zapisu i wskazuje pole lokatora korespondenta

### Requirement: Edycja zapisanego QSO
Program SHALL pozwalać zmienić w zapisanym QSO znak korespondenta, datę i czas UTC, częstotliwość, pasmo, emisję, raporty RST i lokator korespondenta. Zmieniane QSO MUST spełniać te same reguły co nowe QSO. Edycja MUST NOT zmieniać operatora ani powiązania z Profilem QSO.

#### Scenario: Poprawka znaku
- **GIVEN** zapisane QSO ze znakiem DL1ABD
- **WHEN** użytkownik zmienia znak na DL1ABC i zapisuje QSO
- **THEN** QSO ma znak DL1ABC, a jego operator i Profil QSO są bez zmian

#### Scenario: Usunięcie wymaganego pola
- **GIVEN** zapisane QSO
- **WHEN** użytkownik czyści emisję i próbuje zapisać QSO
- **THEN** program odmawia zapisu, a QSO pozostaje bez zmian

## MODIFIED Requirements

### Requirement: Wartość efektywna pola
Wartością efektywną pola danych stacji SHALL być wartość nadpisana w QSO, a gdy jej brak — wartość z powiązanego Profilu QSO. Program MUST pokazywać wartości efektywne i odróżniać wizualnie pola nadpisane od dziedziczonych.

#### Scenario: Rozróżnienie pól w podglądzie QSO
- **GIVEN** QSO z nadpisanym lokatorem i dziedziczonym znakiem stacji
- **WHEN** użytkownik otwiera to QSO w oknie Edycja QSO
- **THEN** program pokazuje lokator jako nadpisany, a znak stacji jako pusty z podpowiedzią wartości dziedziczonej z profilu

#### Scenario: Wyróżnienie nadpisań na liście QSO
- **GIVEN** QSO z nadpisanym lokatorem i dziedziczonym znakiem stacji
- **WHEN** użytkownik ogląda to QSO w oknie Log
- **THEN** lista pokazuje wartości efektywne obu pól i wyróżnia lokator jako nadpisany
