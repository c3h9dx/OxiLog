## ADDED Requirements

### Requirement: Komentarz w New QSO
Okno New QSO w układzie Standard SHALL mieć pole komentarza po polu QTH, w kolejności przechodzenia Tabem. Układ Contest MUST NOT mieć tego pola. Po zapisie QSO pole komentarza MUST zostać wyczyszczone, tak jak pole znaku.

#### Scenario: Zapis z komentarzem
- **GIVEN** aktywny Profil QSO i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC, komentarz „PSE QSL direct” i zapisuje QSO
- **THEN** QSO ma komentarz „PSE QSL direct”, a pole komentarza w New QSO jest puste
