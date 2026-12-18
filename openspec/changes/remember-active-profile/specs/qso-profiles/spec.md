# Spec Delta

## ADDED Requirements

### Requirement: Przywrócenie aktywnego Profilu QSO
Program SHALL zapamiętywać ostatnio aktywny Profil QSO osobno dla każdego logu i po otwarciu logu, także przy starcie programu, MUST ustawić ten profil jako aktywny. Gdy zapamiętanego profilu nie ma już w logu albo log jest otwierany pierwszy raz, program MUST zostawić log bez aktywnego profilu. Wybór profilu MUST NOT zmieniać operatora sesji ani pomijać wyboru operatora w trybie multi-op.

#### Scenario: Start programu z ostatnim profilem
- **GIVEN** log z profilami „Domyślny” i „SOTA”, w którym przed zamknięciem programu aktywny był „SOTA”
- **WHEN** użytkownik uruchamia program, a ten otwiera ostatnio używany log
- **THEN** aktywny jest Profil QSO „SOTA” i można zapisać QSO bez wybierania profilu

#### Scenario: Osobny profil dla każdego logu
- **GIVEN** log A z ostatnio aktywnym profilem „Dom” i log B z ostatnio aktywnym profilem „Zawody”
- **WHEN** użytkownik otwiera log B, a potem log A
- **THEN** po otwarciu logu B aktywny jest „Zawody”, a po otwarciu logu A aktywny jest „Dom”

#### Scenario: Usunięty profil
- **GIVEN** log, którego ostatnio aktywny profil „SOTA” usunięto w innej kopii programu
- **WHEN** użytkownik otwiera ten log
- **THEN** log nie ma aktywnego profilu, a New QSO informuje o braku profilu jak dotąd
