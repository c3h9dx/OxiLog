# Spec Delta

## ADDED Requirements

### Requirement: Imię i QTH w New QSO
Okno New QSO w układzie Standard SHALL mieć pola imienia i QTH korespondenta, po polu lokatora korespondenta, w kolejności przechodzenia Tabem. Po zapisie QSO oba pola MUST zostać wyczyszczone, tak jak pole znaku.

#### Scenario: Zapis z imieniem
- **GIVEN** aktywny Profil QSO i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC, imię „Hans”, QTH „Berlin” i zapisuje QSO
- **THEN** QSO ma imię „Hans” i QTH „Berlin”, a pola imienia i QTH w New QSO są puste
