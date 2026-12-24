# Spec Delta

## ADDED Requirements

### Requirement: Połączenie z bazą logu w Dzienniku
OxiLog SHALL dodawać po angielsku wpisy z nazwą bazy, serwerem i portem: INFO przy połączeniu, rozłączeniu i odzyskaniu połączenia, WARN przy jego utracie. Kolejne nieudane działania w czasie tej samej przerwy MUST NOT powtarzać wpisu o utracie. Sprawdzenie połączenia MUST dawać wpis DEBUG z wynikiem.

#### Scenario: Otwarcie logu
- **WHEN** użytkownik otwiera log w bazie `sp9abc_dom` na db.local jako op1
- **THEN** Dziennik ma wpis INFO `PostgreSQL: connected to sp9abc_dom at db.local:5432 as op1`

#### Scenario: Przerwa w sieci
- **GIVEN** otwarty log PostgreSQL
- **WHEN** sieć znika, trzy działania się nie udają, a po powrocie sieci czwarte się udaje
- **THEN** Dziennik ma jeden wpis WARN `PostgreSQL: connection to sp9abc_dom at db.local:5432 lost` z przyczyną i jeden wpis INFO `PostgreSQL: connection to sp9abc_dom at db.local:5432 restored`

### Requirement: Błędy bazy logu w Dzienniku
Nieudane otwarcie albo utworzenie logu PostgreSQL oraz nieudany zapis SHALL trafić do Dziennika jako wpis ERROR z tą samą treścią, którą program pokazuje użytkownikowi. Żaden wpis, także na poziomie DEBUG, MUST NOT zawierać hasła do bazy.

#### Scenario: Odrzucone hasło
- **GIVEN** uruchomienie z `--debug`
- **WHEN** użytkownik otwiera log z niepoprawnym hasłem
- **THEN** Dziennik ma wpis ERROR o odrzuconym użytkowniku albo haśle, a wpisane hasło nie występuje w żadnym wpisie
