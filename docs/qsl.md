# Karty QSL: od zamówienia do wydruku

Każde QSO ma dwa niezależne stany papierowej karty QSL:

- `qsl_rcvd`: karta **od korespondenta do Ciebie**,
- `qsl_sent`: **Twoja karta do korespondenta**.

Zmiana jednego nigdy nie zmienia drugiego. LoTW i eQSL mają osobne pola i nie są tu opisane ([lotw.md](lotw.md), [eqsl.md](eqsl.md)).

## Pola w bazie i w oknie Edycja QSO

Kolumny tabeli `qso` nazywają się jak pola ADIF, małymi literami.

### Karta od korespondenta

| Kolumna bazy | Pole w oknie Edycja QSO | Wartość |
|---|---|---|
| `qsl_rcvd` | **Karta QSL**, lista | litera stanu z tabeli niżej |
| `qslrdate` | **Karta QSL**, data obok listy | data otrzymania, tylko przy `Y` |

| `qsl_rcvd` | Pozycja listy **Karta QSL** | Kolumna „Karta QSL” w oknie Log |
|---|---|---|
| `N` | „nieotrzymana” | pusta |
| `R` | „zamówiona” | „zamówiona” |
| `Y` | „otrzymana” | data otrzymania, a bez daty „otrzymane” |
| `I` | „pomijana” | pusta |

Po sortowaniu według tej kolumny zamówione karty są razem, między pustymi a otrzymanymi.

### Twoja karta

| Kolumna bazy | Pole w oknie Edycja QSO | Wartość |
|---|---|---|
| `qsl_sent` | **Wysłanie karty QSL**, lista | litera stanu z tabeli niżej |
| `qslsdate` | **Wysłanie karty QSL**, data obok listy | data wysłania, tylko przy `Y` |
| `qsl_sent_via` | **Droga wysłania karty** | `B` „biuro”, `D` „direct”, `E` „elektronicznie” albo pusta |
| `qsl_via` | **Manager QSL** | znak managera albo pusta |

| `qsl_sent` | Pozycja listy **Wysłanie karty QSL** |
|---|---|
| `N` | „niewysłana” |
| `R` | „poproszono o kartę” |
| `Q` | „w kolejce do druku” |
| `Y` | „wysłana” |
| `I` | „nie wysyłać” |

W bazie daty mają postać `RRRRMMDD`, a w oknie `RRRR-MM-DD`. Pusta data przy „otrzymana” albo „wysłana” oznacza dzisiejszą (UTC).

## 1. Zamawiasz kartę u korespondenta

```
 qsl_rcvd:   N  ------------->  R  ------------->  Y + qslrdate
        nieotrzymana       zamówiona            otrzymana
```

1. Zamawiasz kartę, np. przez OQRS w Club Log.
2. W Edycji QSO ustaw **Karta QSL** na „zamówiona”. Zamówienia z OQRS w Club Log możesz oznaczyć jednym poleceniem: **Synchronizacja → Pobierz zamówienia OQRS z Club Log**. Club Log nie podaje jednak wszystkich zamówień. Stan `R` przychodzi też z importu ADIF (`QSL_RCVD` R), a eksport ADIF go zapisuje.
3. Gdy karta przyjdzie, ustaw **Karta QSL** na „otrzymana”.

Tylko karta otrzymana (`Y`) potwierdza QSO do DXCC i dyplomów. W tym przypadku nic nie drukujesz.

## 2. Korespondent prosi o Twoją kartę

```
 qsl_sent:   N  -------->  R  -------->  Q  -------->  Y + qslsdate
       niewysłana    poproszono    w kolejce       wysłana
                     o kartę       do druku
```

1. Dostajesz prośbę, np. z OQRS, mailem albo razem z kartą. W **Wysłanie karty QSL** ustaw „poproszono o kartę”. Ten krok jest tylko notatką i można go pominąć.
2. Gdy chcesz wysłać kartę, ustaw „w kolejce do druku”. Możesz też wybrać **Droga wysłania karty** i wpisać **Manager QSL**.
3. Wybierz **QSL → Drukuj karty…**. Okno pokazuje tylko karty „w kolejce do druku”; „poproszono o kartę” nie wystarczy.
4. Wydrukuj naklejki. Program zapyta, czy oznaczyć karty jako wysłane:
   - **Oznacz jako wysłane** ustawia „wysłana” z dzisiejszą datą UTC,
   - **Zostaw w kolejce** nic nie zmienia, np. po zacięciu papieru.

Jeśli nie chcesz odpowiadać, ustaw „nie wysyłać”.

## 3. Dostajesz kartę bez zamawiania

1. Ustaw **Karta QSL** na „otrzymana”.
2. Jeśli chcesz odesłać swoją kartę, ustaw osobno „w kolejce do druku” w **Wysłanie karty QSL**. Program nie robi tego sam.

## Napis na naklejce

| Napis | Kiedy |
|---|---|
| „TNX QSL” | wszystkie łączności na naklejce mają `qsl_rcvd` = `Y` |
| „PSE QSL” | w każdym innym przypadku, także przy `R` |

## Club Log i OQRS

Prośby o Twoją kartę przez biuro importujesz z pliku. Własne zamówienia pobierasz poleceniem **Synchronizacja → Pobierz zamówienia OQRS z Club Log** ([club-log.md](club-log.md)). Próśb direct OxiLog nie pobiera: ich stany ustawiasz sam albo przychodzą z importu ADIF.

| OQRS w Club Log | Kto prosi | Odpowiednik w OxiLog |
|---|---|---|
| Outbound (wychodzące) | Ty o kartę korespondenta | `qsl_rcvd` = `R` po pobraniu zamówień |
| Inbound (przychodzące) | korespondent o Twoją kartę | `qsl_sent`: przez biuro `Q` po imporcie pliku, direct ustawiasz sam |

Club Log nie wie o wydruku z OxiLog, więc prośbę załatwioną w OxiLog trzeba też zamknąć w Club Log.

### Import próśb przez biuro

1. Zaloguj się na stronie Club Log i pobierz z OQRS plik ADIF z prośbami („OQRS ADIF Download”). Każdy znak stacji, np. SP9ABC i JW/SP9ABC, ma osobny plik.
2. W OxiLog wybierz **QSL → Importuj prośby o karty z Club Log…** i wskaż plik. Club Log nie musi być włączony w Ustawieniach.
3. Sprawdź raport. Prośby bez pasującego QSO pokazuje przycisk **Pokaż problematyczne**.
4. Karty są już w oknie **QSL → Drukuj karty…**.
5. Po wydruku zamknij prośby na stronie Club Log.

Prośba pasuje tylko do QSO ze znakiem stacji z nagłówka pliku. Poza tym liczą się znak korespondenta, pasmo, grupa emisji i czas (±30 min).

| `qsl_sent` przed importem | Po imporcie |
|---|---|
| `N`, `R` | `Q`, a pusta `qsl_sent_via` zmienia się na `B` |
| `Q` | `Q`, a pusta `qsl_sent_via` zmienia się na `B` |
| `Y`, `I` | bez zmian |

Ustawiona wcześniej droga, np. direct, zostaje. Ten sam plik możesz wczytać ponownie: karty wysłane się nie zmienią.

**Nie wczytuj tego pliku jako potwierdzeń LoTW lub eQSL ani zwykłym importem ADIF.** Club Log wpisuje w nim `QSL_RCVD` = `Y`, choć żadna karta do Ciebie nie przyszła: oznacza to tylko prośbę złożoną elektronicznie. Inne polecenia mogłyby przez to fałszywie potwierdzić QSO. Import próśb pomija to pole.
