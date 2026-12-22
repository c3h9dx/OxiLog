# Design

## Context

- `Multiplier` ma tylko `when` (własna stacja), `kind` i `per`. Kraju korespondenta nie da się w nim ograniczyć.
- `mult_keys` w `contest/state.rs` liczy mnożniki dla wyniku, dla podpowiedzi w New QSO i dla spotów, więc jedna zmiana obejmuje wszystkie trzy miejsca.
- Wpis `001ACC` i `1 ACC` działa po `add-pga-contests`.
- Próba na obecnym kodzie: dla stacji z Polski wiersze Cabrillo zgadzały się z przykładami obu organizatorów, wynik REF był poprawny, a UBA wyszło 144 zamiast 96.

Źródła: [REF, regulamin dla stacji zagranicznych](https://concours.r-e-f.org/reglements/actuels/reg_cdfhfdx.pdf), regulamin francuski i przykłady logów ze strony [concours.r-e-f.org](https://concours.r-e-f.org/), [UBA DX 2027](https://www.uba.be/en/hf/contest-rules/uba-dx-contest) i [przykład Cabrillo UBA](https://www.uba.be/sites/default/files/media/files/Cabrillo%20example_0.txt), [ADIF 3.1.8](https://www.adif.org/318/ADIF_318.htm) (`Contest_ID` i departamenty w `STATE`).

## Goals / Non-Goals

**Goals:**

- Wynik w oknie Contest zgodny z regulaminem dla stacji z Polski i dla gospodarzy zawodów.
- Nowe możliwości definicji nadają się też do innych zawodów.

**Non-Goals:**

- Premia UBA za odsetek łączności z Belgią. Organizator dolicza ją po sprawdzeniu logów, a regulamin nie podaje zaokrąglania.
- Pilnowanie czasu pracy, reguły 10 minut i zgodności kategorii z logiem.
- REF 160 m: osobne zawody w listopadzie, bez znalezionego przykładu Cabrillo.

## Decisions

### D1. `other` i `except` w mnożniku

```ron
multipliers: [
    (when: NotDxcc([209]), other: Dxcc([230, 227]), kind: Dxcc, per: Band),
    (when: Any, kind: Field("uba_section"), except: ["XXX"], per: Band),
]
```

- `other` to taki sam warunek na kraj jak `other` w `opponents`, domyślnie `Any`. Dotyczy kraju z QSO.
- `except` to lista wartości pola wymiany, porównywana bez względu na wielkość liter. Przy innym rodzaju mnożnika jest błędem definicji.
- `Multiplier` odrzuca nieznane pola. Bez tego literówka w `other` po cichu zaliczałaby wszystkie kraje.

Odrzucone: nazwane zbiory krajów w kodzie (np. `CountrySet("eu")`), bo zmiana listy wymagałaby nowej wersji programu, a regulamin UBA mówi o krajach UE „w chwili zawodów”. Odrzucone: usunięcie `XXX` z dozwolonych sekcji, bo takiego QSO nie dałoby się zapisać.

### D2. Mnożnik `Prefix` według WPX

Regulamin UBA podaje wzory ONx, OOn–OTn z jedną cyfrą i nie opisuje znaków okolicznościowych ani łamanych. Własne zawody [UBA PSK63 Prefix](https://www.uba.be/en/hf/contest-rules/uba-psk63-prefix-contest) liczą prefiksy według zasad WPX, więc przyjmujemy tę samą regułę. Dla zwykłych znaków oba sposoby dają to samo. Reguła jest osobną funkcją bez zależności od listy krajów poza rozpoznaniem, która część znaku z ukośnikiem wskazuje kraj.

Do Belgii ogranicza go `other: Dxcc([209])`.

### D3. Kolejność w `exchange`

Pierwsza pozycja obowiązuje, gdy kraj jest nieznany. W obu zawodach pierwsza jest wymiana z numerem, bo stacje `/MM` nadają numer. Punktów za `/MM` program nie rozstrzygnie: takie QSO zostaje oznaczone jako nieocenione, tak jak w CQ WW.

### D4. REF

| | Wartość |
|---|---|
| Stacje francuskie (DXCC) | 227 F, 214 TK, 79 FG, 169 FH, 516 FJ, 213 FS, 84 FM, 453 FR, 63 FY, 277 FP, 162 i 512 FK, 175, 508, 509 i 36 FO, 298 FW, 10, 41, 99, 124, 131 i 276 FT |
| Wymiana | `Choice` „department”: `F` 01–19, 21–95, 2A, 2B z `adif: State`; `HQ` 00; `DOM` prefiksy FG FH FJ FK FM FO FP FR FS FT FW FY |
| Własna grupa | francuska z `my_state` |
| Punkty spoza Francji | ten sam kontynent 1, inny 3 |
| Punkty z Francji | francuska 6 albo 15, zagraniczna 1 albo 2 (ten sam albo inny kontynent) |
| Mnożniki | pole „department” na paśmie; dla francuskich także `Dxcc` z `other: NotDxcc(francuskie)` |

`Choice` zamiast `Text`, bo do `STATE` może trafić tylko departament: `00` i `FM` nie są wartościami ADIF.

FS nie ma w tabeli regulaminu, która przypisuje Saint-Martin prefiks FJ. Przyjmujemy oba, żeby dało się zapisać to, co stacja faktycznie nada.

### D5. UBA DX

| | Spoza Belgii | Z Belgii |
|---|---|---|
| Punkty | Belgia 10, kraj UE 3, inne 1 | Belgia 1, kraj UE 2, inne 3 |
| Mnożniki na paśmie | sekcje, prefiksy belgijskie, kraje UE | sekcje, wszystkie kraje DXCC |

- Kraje UE to 41 pozycji DXCC z regulaminu 2027. Obejmują FG, FM, FR, FY, EA8, CT3 i SV/A, a nie obejmują np. EA9.
- Rosja (54, 15, 126, 61) i Białoruś (27) mają 0 punktów w pierwszej regule i są wyłączone z mnożnika krajów dla stacji belgijskich.
- Sekcje: pole wymiany `uba_section` z 84 skrótami z regulaminu, razem z `UBA` i `XXX`. Nazwa odróżnia je od sekcji innych organizacji, np. ARRL.
- Własnej sekcji nie ma w profilu, bo ADIF nie ma na nią pola. Operator z Belgii wpisuje ją przy pierwszym QSO, a program przenosi ją na następne.

### D6. Cabrillo

Oba bez `joined`, `serial_digits: 3`. Szerokość kolumny wymiany: REF 6, UBA 8.

| Zawody | Kategorie |
|---|---|
| REF | SINGLE-OP i MULTI-OP (HIGH, LOW, QRP) dla wszystkich; dla stacji francuskich jeszcze SINGLE-OP YOUTH, SINGLE-OP na jednym paśmie i MULTI-MULTI; CHECKLOG |
| UBA spoza Belgii | SINGLE-OP na wszystkich pasmach (HIGH, LOW, QRP), SINGLE-OP na jednym paśmie (HIGH, LOW), MULTI-OP, CHECKLOG |
| UBA z Belgii | SINGLE-OP z `CATEGORY-TIME` (HIGH, LOW), SINGLE-OP QRP, MULTI-OP, CHECKLOG |

Program nie dobiera kategorii do kraju, więc nazwy kategorii tylko dla gospodarzy zaczynają się od `F` albo `ON`. Kategorii BASE (licencja ON3) nie ma, bo regulamin nie podaje jej zapisu w Cabrillo.

### D7. Etykiety i Dziennik

Dochodzą etykiety „Sekcja UBA”, „Departament” i „Prefiks”. Nowych wpisów w Dzienniku nie ma: obowiązują dotychczasowe wpisy o błędzie definicji (WARN), odrzuconym QSO (ERROR) i eksporcie Cabrillo (INFO, WARN, ERROR). Testy sprawdzają je dla nowych przypadków.

## Risks / Trade-offs

- [UBA liczy prefiksy znaków okolicznościowych inaczej niż WPX, np. OR70 jako OR7] → różnica najwyżej kilku mnożników w szacowanym wyniku; opis w `contests/README.md`.
- [Lista sekcji albo krajów UE zmieni się przed zawodami] → wystarczy zmienić plik definicji; przed terminem porównać go z regulaminem.
- [Nowa sekcja nieobecna na liście] → zapis QSO jest wstrzymany; użytkownik dopisuje ją we własnej kopii definicji.
- [Nagłówki przyjęte z przykładów, bez próby wysłania] → użytkownik sprawdza plik na stronie organizatora, gdy zacznie ona przyjmować logi z tych zawodów.
