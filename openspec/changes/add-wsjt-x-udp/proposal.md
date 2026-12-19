# Propozycja

## Dlaczego

Operator pracujący w WSJT-X powinien widzieć odebrane stacje w Clusterze i mieć zapisane QSO w HLog bez ręcznego przepisywania. HLog zna też kraje już zaliczone w logu i może przekazać tę informację WSJT-X.

## Co się zmienia

- Dodać włączaną integrację UDP z WSJT-X na tym samym komputerze, z konfigurowalnym portem i domyślną wartością 2237.
- Przekształcać dekody zawierające rozpoznawalny znak nadawcy w spoty podpisane „WSJT-X” w kolumnie Serwer. Dodać przełącznik widoczności obok przełączników serwerów w oknie Cluster.
- Zapisywać rekord z `LoggedADIF` w otwartym logu, z Profilem QSO aktywnym przy przyjęciu komunikatu lub z `profile_id = NULL`, gdy profil nie jest wybrany.
- Odsyłać `HighlightCallsign` do instancji, która wysłała dekod wskazujący nowy podmiot DXCC według bieżącego logu.

## Możliwości

### Nowe możliwości

- `wsjt-x-integration` — ustawienia i obsługa lokalnej sesji UDP oraz wyróżnianie znaków w WSJT-X.

### Zmieniane możliwości

- `dx-cluster` — źródło spotów WSJT-X i niezależny przełącznik jego widoczności.
- `qso-logging` — przyjmowanie gotowych QSO z `LoggedADIF` z opcjonalnym powiązaniem z profilem.

## Wpływ

- `crates/app`: obsługa UDP, ustawienia, integracja z Clusterem i stanem DXCC.
- `crates/core`: odczyt ADIF i ścieżka zapisu rekordu z czasem dostarczonym przez WSJT-X. Wspólny parser ADIF już istnieje, a mapowanie pól powinno być współdzielone z `add-adif-exchange` przy wdrażaniu tej zmiany.
- Konfigurację obu programów i zakres obsługiwanych komunikatów opisze README. Nazwa „WSJT-X” w tabeli jest etykietą źródła dekodów.
