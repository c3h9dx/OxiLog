# Zmiany specyfikacji

## MODIFIED Requirements

### Requirement: Raport importu ze slave
Po imporcie program SHALL podać liczby QSO: nowych, ponownie zaimportowanych, podwójnie zalogowanych i niezgodnych oraz liczbę utworzonych profili. Niezgodne, a po nich podwójnie zalogowane, MUST być problematycznymi wpisami (`adif-exchange`) z danymi ze slave. Komentarz podwójnie zalogowanego MUST podawać odpowiadające QSO mastera, a niezgodnego różniące się pola z wartościami obu stron. Każdy komentarz MUST wskazywać QSO w logu mastera.

#### Scenario: Import mieszany
- **GIVEN** slave z 47 nowymi QSO, 12 niezmienionymi od poprzedniego importu i jednym ze zmienionym raportem
- **WHEN** użytkownik importuje
- **THEN** raport podaje 47 nowych, 12 ponownie zaimportowanych, 0 podwójnie zalogowanych i 1 niezgodne, a komentarz jedynego problematycznego wpisu podaje raport mastera i slave

#### Scenario: Różnica z profilu
- **GIVEN** zaimportowane QSO, którego profil ma teraz na slave inny lokator stacji
- **WHEN** użytkownik importuje ponownie
- **THEN** komentarz wpisu podaje lokator stacji z mastera i ze slave, a rekord ma `MY_GRIDSQUARE` ze slave

#### Scenario: Podwójnie zalogowane QSO
- **GIVEN** master z QSO z DL1ABC na 20M w CW o 12:30 i slave z tą samą łącznością o 12:32 pod innym identyfikatorem
- **WHEN** użytkownik importuje i otwiera problematyczne wpisy
- **THEN** rekord ma `TIME_ON` 123200, a komentarz podaje QSO mastera z czasem 12:30

#### Scenario: Rekord jak w eksporcie
- **GIVEN** niezgodne QSO, które na slave ma profil „SOTA”, własny szczyt z profilu i pole dodatkowe `NOTES`
- **WHEN** użytkownik otwiera problematyczne wpisy
- **THEN** rekord ma te same pola co w eksporcie ADIF tego QSO na slave, także `APP_OXILOG_PROFILE_NAME`, `MY_SOTA_REF` i `NOTES`
