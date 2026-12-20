## MODIFIED Requirements

### Requirement: Lista QSO w oknie Log
Okno Log SHALL pokazywać QSO otwartego logu w tabeli z kolumnami: czas UTC, znak, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, imię korespondenta, QTH korespondenta, operator, znak stacji, lokator stacji, Profil QSO. Pola nadpisane w QSO MUST być wyróżnione. Okno MUST pokazywać liczbę QSO spełniających bieżące kryteria.

#### Scenario: Nowe QSO na liście
- **GIVEN** otwarte okno Log
- **WHEN** użytkownik zapisuje QSO w New QSO
- **THEN** QSO pojawia się w oknie Log bez ręcznego odświeżania, a liczba QSO rośnie o jeden

#### Scenario: Imię i QTH w tabeli
- **GIVEN** zapisane QSO z imieniem „Hans” i QTH „Berlin”
- **WHEN** użytkownik otwiera okno Log
- **THEN** wiersz QSO ma w kolumnach imienia i QTH wartości „Hans” i „Berlin”, a kliknięcie nagłówka kolumny imienia sortuje listę według imienia
