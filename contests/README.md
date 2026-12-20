# Definicje zawodów OxiLog

Pliki skopiuj do katalogu danych OxiLog pod ścieżką `cache/contests/`. Edytuj kopie lokalne, aby dostosować definicję.

- SP DX: [regulamin 2026](https://spdxcontest.pzk.org.pl/2026/rules.php), w tym kody 16 województw.
- CQ WW: [regulamin 2026](https://cqww.com/rules/rules_cs_2026.pdf), w tym kraje WAE oraz IG9/IH9.
- ARRL DX: [regulamin](https://contests.arrl.org/ContestRules/DX-Rules.pdf) i [skróty prowincji](https://contests.arrl.org/contestmultipliers.php?a=ve), w tym DC oraz osobne oznaczenia NF i LB.
- IARU HF: [regulamin](https://contests.arrl.org/ContestRules/IARU-HF-Rules.pdf) i [skróty organizacji członkowskich](https://www.iaru.org/reference/member-societies/). Lista obejmuje również IARU, a osobny wariant zawiera AC, R1, R2 i R3.

## Punktacja

Opcjonalna lista `scoring` określa punkty za zaliczone QSO. OxiLog sprawdza reguły po kolei, a punkty przyznaje pierwsza reguła, której wszystkie warunki z listy `when` są spełnione. Reguła bez warunków pasuje zawsze. Gdy żadna reguła nie pasuje, QSO ma 0 punktów. Plik bez `scoring` nadal działa: okno „Contest” pokazuje wtedy QSO i mnożniki, a punkty i wynik oznacza jako niedostępne.

Wynik to suma punktów QSO pomnożona przez liczbę zdobytych mnożników. Mnożniki z `per: Band` liczą się osobno na każdym paśmie, a z `per: Once` raz w zawodach.

Warunki opisują stację własną (`Station…`) i korespondenta (`Other…`):

| Warunek | Spełniony, gdy |
| --- | --- |
| `Station(Dxcc([269]))`, `Other(NotDxcc([291, 1]))` | kraj DXCC stacji jest na liście albo poza nią |
| `StationCont(["NA"])`, `OtherCont(["EU"])` | kontynent stacji jest na liście (`AF`, `AN`, `AS`, `EU`, `NA`, `OC`, `SA`) |
| `SameCountry` | obie stacje są w tym samym kraju DXCC |
| `SameCountrySet("cq-ww")` | obie stacje są w tym samym kraju listy CQ WW (z krajami WAE) |
| `SameCont` | obie stacje są na tym samym kontynencie |
| `SameCqZone`, `SameItuZone` | obie stacje są w tej samej strefie CQ albo ITU |
| `Exchange("hq")` | odebrana wymiana jest wariantem `hq` pola `Choice` |
| `Not(…)` | warunek w nawiasie nie jest spełniony |

Kraj, kontynent i strefy korespondenta pochodzą z QSO i odebranej wymiany. Dane stacji własnej pochodzą z QSO albo z profilu (`MY_DXCC`, `MY_CQ_ZONE`, `MY_ITU_ZONE`, `STATION_CALLSIGN`). Kontynent OxiLog ustala z listy krajów. Jeśli do rozstrzygnięcia reguły brakuje danych, a żadna wcześniejsza reguła nie pasowała, QSO zostaje bez punktów. Okno oznacza wtedy wynik jako niepełny i podaje liczbę takich QSO.

Przykład z CQ WW:

```ron
scoring: [
    (when: [SameCountrySet("cq-ww")], points: 0),
    (when: [Not(SameCont)], points: 3),
    (when: [StationCont(["NA"])], points: 2),
    (points: 1),
],
```
