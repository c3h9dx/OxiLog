# Projekt techniczny diagnostyki dopasowań DXCC

## Context

`CtyList::lookup()` rozpoznaje znak z kopii Country Files. Podgląd w `dxcc_view.rs` i zapis w `app.rs` używają tej samej metody, która zwraca podmiot i strefy, ale pomija klucz dopasowania. Zapis zamienia wynik na `DxccFields`, a statystyki odczytują zapisane wartości.

Odczyt lokalnego cache z 18 grudnia 2026 r. i pliku `crates/core/testdata/cty.csv` daje te same wpisy dla zgłoszonych przykładów.

| Znak | Klucz w pliku | DXCC | CQ | ITU |
|---|---|---|---:|---:|
| KL7 | Prefiks KL | 6 Alaska | 1 | 1 |
| KL7S | `=KL7S(3)[6]` w wierszu USA | 291 USA | 3 | 6 |
| KL7AR | `=KL7AR(4)[7]` w wierszu USA | 291 USA | 4 | 7 |
| KL7AA | Prefiks KL | 6 Alaska | 1 | 1 |

W obu plikach przegląd zwykłych wierszy DXCC nie wykazał sprzecznych powtórzeń kluczy pełnych znaków lub prefiksów. Wpisy wspólne z WAE, np. `4U1VIC`, mają osobną interpretację zawodów. W obu plikach jest dokładny wpis dla `RA0LQ/MM`. Obecny wczesny powrót z `exact` przypisuje kraj przed sprawdzeniem `/MM`. Publiczne dane o znaku mogą pokazywać inną lokalizację zależnie od okresu. QRZ pokazuje USA dla KL7S, a dokumentacja stacji KL7AR opisuje lokalizację na Alasce w 2003 r. Do rozstrzygnięcia konkretnego QSO potrzebna jest lokalizacja stacji w czasie łączności. [Format Country Files](https://www.country-files.com/cty-dat-format/), [Wpis KL7S w QRZ](https://www.qrz.com/db/KL7S), [Dokumentacja stacji KL7AR](https://galvanizeit.org/project-gallery/amateur-radio-station-kl7ar?sector=recreation-entertainment)

## Goals / Non-Goals

**Goals**

- Podgląd pokazuje regułę, z której wynikają dane zapisywane w QSO.
- Rozpoznawanie DXCC egzekwuje regułę `/MM` i `/AM` również przy trafieniu dokładnym.

**Non-Goals**

- Automatyczne ustalanie rzeczywistego QTH z rejestru znaków i przepisywanie wcześniej zapisanych rekordów.
- Przebudowa reguł zawodów, w tym naliczania mnożnika strefowego dla stacji morskich.

## Decisions

### Wynik dopasowania w rdzeniu

Dodać do klasyfikatora wariant odczytu zwracający `DxccInfo` oraz rodzaj i wartość wybranego klucza. Rozróżnić pełny znak, prefiks całego znaku i dopasowanie jednej z części znaku łamanego. `lookup()` pobiera podstawowe dane z tego samego wyniku. Dzięki temu zapis, import uzupełniający brakujące DXCC i podgląd używają jednolitych reguł. Przy trafieniu dokładnym dodatkowy odczyt prefiksu może dostarczyć podmiot porównawczy dla okna, bez wpływu na zapis. Dwa niezależne klasyfikatory w rdzeniu i widoku mogłyby rozjechać się przy wyjątkach i ukośnikach.

W klasyfikacji DXCC sprawdzić `MM` i `AM` jako osobne człony po ukośniku przed zwróceniem trafienia dokładnego. Zachować osobny tryb wyszukiwania CQ WW z dotychczasową kolejnością i nakładką WAE. Nie przenosić wykluczenia w sposób, który usunie z klasyfikacji konkursowej istniejące dane pomocnicze. Testy `4U1VIC`, `IH9ABC` i `RA0LQ/MM` mają sprawdzać obie ścieżki osobno. Globalna zmiana kolejności w obu trybach naruszałaby zakres poprawki DXCC.

### Informacja w oknie DXCC

Dodać wiersz pod obecną informacją o podmiocie i strefach. Dla KL7AR może brzmieć „Country Files — pełny znak KL7AR, podmiot z prefiksu KL — Alaska”. Dotychczasowy wiersz CQ/ITU pokazuje strefy trafienia 4/7. Gdy nie ma wyniku, użyć obecnego zachowania okna. Wiersz znajduje się przed tabelą postępu i pojawia się także podczas wczytywania statystyk. Dane pozostają dostępne z kopii lokalnej i obliczane dla znaku bez zapytań sieciowych.

Ręczna korekta udokumentowanego QTH korzysta z istniejącej Edycji QSO. Wyniki porównawcze mogą wskazać rekordy do sprawdzenia. Rozbieżność prefiksu z wyjątkiem sama w sobie nie jest podstawą do zmiany kraju ani stref zapisanego QSO. Domyślne pomijanie dokładnych wpisów dla KL7 unieważniłoby prawidłowe wyjątki również dla innych rodzin znaków.

## Risks / Trade-offs

- [Aktualizacja Country Files zmienia przypisania znaków] → Regresje najważniejszych zasad używają przypiętej kopii testowej i pokazują oczekiwane wartości dla tej kopii. Przy realnym QSO decydują dowody dotyczące łączności.
- [Wspólny resolver służy różnym funkcjom] → Sprawdzić dane w zapisanym QSO i regułę odrębną dla CQ WW. Utrzymać szybkie wyszukiwanie i obecny limit opóźnienia okna DXCC.
