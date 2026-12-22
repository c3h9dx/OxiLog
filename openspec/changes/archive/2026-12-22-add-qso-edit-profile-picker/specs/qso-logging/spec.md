# Spec Delta

## MODIFIED Requirements

### Requirement: Edycja zapisanego QSO
Program SHALL pozwalać zmienić w zapisanym QSO wszystkie pola łączności, między innymi znak korespondenta, datę i czas UTC, częstotliwość, pasmo, emisję, raporty RST, lokator korespondenta i referencje korespondenta. Zmieniane QSO MUST spełniać te same reguły co nowe QSO. Edycja MUST NOT zmieniać operatora. Powiązanie z Profilem QSO MUST zmieniać się tylko wtedy, gdy użytkownik wybierze inny profil.

#### Scenario: Poprawka znaku
- **GIVEN** zapisane QSO ze znakiem DL1ABD
- **WHEN** użytkownik zmienia znak na DL1ABC i zapisuje QSO
- **THEN** QSO ma znak DL1ABC, a jego operator i Profil QSO są bez zmian

#### Scenario: Usunięcie wymaganego pola
- **GIVEN** zapisane QSO
- **WHEN** użytkownik czyści emisję i próbuje zapisać QSO
- **THEN** program odmawia zapisu, a QSO pozostaje bez zmian

#### Scenario: Dopisanie referencji SOTA
- **GIVEN** zapisane QSO z OK1ABC/P bez referencji korespondenta
- **WHEN** użytkownik wpisuje w Edycji QSO referencję SOTA korespondenta OK/KR-001 i zapisuje QSO
- **THEN** QSO ma referencję SOTA korespondenta OK/KR-001

## ADDED Requirements

### Requirement: Wybór Profilu QSO w Edycji QSO
Edycja QSO SHALL mieć listę wszystkich Profili QSO logu, także zablokowanych, z zaznaczonym profilem tego QSO. QSO bez profilu MUST nie mieć zaznaczenia i MAY dostać profil. Lista MUST NOT pozwalać na odpięcie QSO od profilu. Po wyborze innego profilu formularz MUST od razu pokazać dane stacji dziedziczone z tego profilu, a QSO MUST zmienić się dopiero po zapisaniu. Profil i pola łączności MUST zapisać się razem albo wcale.

#### Scenario: Przeniesienie QSO do innego profilu
- **GIVEN** QSO w profilu „Dom” z lokatorem JO90 i profil „Wakacje” z lokatorem JO82
- **WHEN** użytkownik wybiera w Edycji QSO profil „Wakacje” i zapisuje QSO
- **THEN** QSO jest w profilu „Wakacje” z lokatorem stacji JO82, a operator i pola łączności są bez zmian

#### Scenario: Podgląd przed zapisem
- **GIVEN** otwarta Edycja QSO z profilu „Dom”
- **WHEN** użytkownik wybiera profil „Wakacje” z lokatorem JO82 i anuluje edycję
- **THEN** formularz przed anulowaniem pokazywał lokator stacji JO82, a QSO pozostaje w profilu „Dom”

#### Scenario: QSO bez profilu
- **GIVEN** QSO bez profilu, z własnym znakiem stacji SP9OLD
- **WHEN** użytkownik wybiera w Edycji QSO profil „Dom” ze znakiem SP9ABC i zapisuje QSO
- **THEN** QSO jest w profilu „Dom” i ma znak stacji SP9ABC

#### Scenario: Błąd w polu łączności
- **WHEN** użytkownik wybiera inny profil, czyści emisję i próbuje zapisać QSO
- **THEN** program odmawia zapisu, a QSO pozostaje w dotychczasowym profilu

#### Scenario: QSO z aktywnych zawodów
- **GIVEN** aktywny tryb Contest z profilem, w którym jest jedno QSO
- **WHEN** użytkownik przenosi to QSO do profilu spoza zawodów
- **THEN** okno Contest pokazuje zero QSO

### Requirement: Dane stacji po zmianie profilu
Po zapisaniu QSO z innym profilem pola własnej stacji, które przy powiązanym profilu są tylko do odczytu, SHALL pochodzić z nowego profilu. Ich wcześniejsze wyjątki z importu MUST zniknąć: zachowanie wyjątków przy ręcznym zapisie dotyczy tylko zapisu bez zmiany profilu. Nadpisania pozostałych pól stacji MUST zostać, a pola bez nadpisania MUST mieć wartość z nowego profilu.

#### Scenario: Wyjątek z importu
- **GIVEN** QSO w profilu „Dom” z wyjątkiem lokatora JO91 i profil „Wakacje” z lokatorem JO82
- **WHEN** użytkownik przenosi QSO do profilu „Wakacje”
- **THEN** QSO dziedziczy lokator JO82 bez oznaczenia wyjątku

#### Scenario: Nadpisana moc
- **GIVEN** QSO z mocą nadpisaną na 5 W, bez nadpisania anteny, i profil „Wakacje” z mocą 100 W i anteną GP
- **WHEN** użytkownik przenosi QSO do profilu „Wakacje”
- **THEN** QSO ma moc 5 W i antenę GP
