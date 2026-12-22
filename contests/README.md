# Definicje zawodów OxiLog

Te pliki są dołączone do paczek programu. Aby zmienić definicję, skopiuj plik pod tą samą nazwą do katalogu `contests` w katalogu danych OxiLog i zmień kopię: zastąpi ona definicję z paczki. Plik o nowej nazwie dodaje zawody. Ścieżki dla macOS, Windows i Linuksa podaje `README.md` programu. Pełną składnię z przykładami opisuje `docs/contest-definitions.md` w repozytorium.

- SP DX: [regulamin 2026](https://spdxcontest.pzk.org.pl/2026/rules.php), w tym kody 16 województw.
- CQ WW: [regulamin 2026](https://cqww.com/rules/rules_cs_2026.pdf), w tym kraje WAE oraz IG9/IH9.
- ARRL DX: [regulamin](https://contests.arrl.org/ContestRules/DX-Rules.pdf) i [skróty prowincji](https://contests.arrl.org/contestmultipliers.php?a=ve), w tym DC oraz osobne oznaczenia NF i LB.
- IARU HF: [regulamin](https://contests.arrl.org/ContestRules/IARU-HF-Rules.pdf) i [skróty organizacji członkowskich](https://www.iaru.org/reference/member-societies/). Lista obejmuje również IARU, a osobny wariant zawiera AC, R1, R2 i R3.

- PGA-TEST i PGA-DIGI: regulaminy [PGA-TEST 2026](https://pga-zawody.pzk.pl/readarticle.php?article_id=20) i [PGA-DIGI 2026](https://pga-zawody.pzk.pl/readarticle.php?article_id=21).

`contest_id` pochodzi z [listy `Contest_ID` w ADIF](https://www.adif.org/318/ADIF_318.htm). Zawodów PGA na niej nie ma, więc mają nazwy z regulaminu.

## Zawody PGA

- **Kod gminy wpisz w profilu w polu Powiat**, w całości, np. `LN02`. Sam skrót powiatu (`LN`) wstrzyma zapis QSO. Kody są na [liście gmin](https://pga-zawody.pzk.pl/lista.php).
- **Na każdą turę miesięczną utwórz osobny profil.** Numery i duplikaty liczą się w obrębie profilu.
- Odebraną grupę można wpisać jako `001KS01`, `1KS01` albo `001 KS01`. Kod trafia też do powiatu korespondenta.
- Program sprawdza układ kodu (dwie litery i dwie cyfry), ale nie to, czy taka gmina istnieje.

## Punktacja

Opcjonalna lista `scoring` określa punkty za zaliczone QSO. OxiLog sprawdza reguły po kolei, a punkty przyznaje pierwsza reguła, której wszystkie warunki z listy `when` są spełnione. Reguła bez warunków pasuje zawsze. Gdy żadna reguła nie pasuje, QSO ma 0 punktów. Plik bez `scoring` nadal działa: okno „Contest” pokazuje wtedy QSO i mnożniki, a punkty i wynik oznacza jako niedostępne.

Wynik to suma punktów QSO pomnożona przez liczbę zdobytych mnożników, a w zawodach bez mnożników sama suma punktów. Mnożniki z `per: Band` liczą się osobno na każdym paśmie, a z `per: Once` raz w zawodach.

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

## Eksport Cabrillo — definicje dla edycji 2026

Wspólne pola wiersza to częstotliwość HF w kHz, emisja (CW, PH albo oznaczenie z definicji), data i minuta UTC, znak, raport i grupa każdej strony. Nagłówek zawiera CONTEST, CALLSIGN i deklarację kategorii. Dla kategorii wielooperatorskich należy podać OPERATORS. LOCATION opisuje lokalizację zawodniczą. Dane kontaktowe pochodzą z formularza. CHECKLOG zawiera własne QSO do kontroli. [Nagłówki WWROF](https://wwrof.org/cabrillo/cabrillo-v3-header/) · [Wiersz QSO](https://wwrof.org/cabrillo/cabrillo-qso-data/)

- CQ-WW-CW i CQ-WW-SSB — obie stacje podają raport i strefę CQ. Kategorie jednooperatorskie rozróżniają pasmo, moc i wspomaganie. Dla multi-single i multi-two wymagane jest oznaczenie nadajnika 0/1 w każdym QSO. Obsługa kategorii specjalnych wymaga odpowiedniej deklaracji STATION lub OVERLAY. [Regulamin](https://cqww.com/rules/) · [Format i nagłówki](https://www.cqww.com/cabrillo.htm)
- ARRL-DX-CW i ARRL-DX-SSB — W/VE podaje stan/prowincję, DX moc. Kategorie SO oraz SO Unlimited dopuszczają QRP, LOW i HIGH, jedno lub wszystkie pasma. Multi-single dopuszcza LOW i HIGH, multi-two i multi-multi HIGH. W multi-two wymagany jest identyfikator nadajnika. [Regulamin ARRL DX](https://contests.arrl.org/ContestRules/DX-Rules.pdf)
- IARU-HF — raport i strefa ITU, skrót organizacji HQ lub oznaczenie oficjela. SO/SO Unlimited dopuszczają CW, SSB lub MIXED i trzy klasy mocy; kategorie wielooperatorskie są mieszane. [Regulamin IARU HF](https://contests.arrl.org/ContestRules/IARU-HF-Rules.pdf)
- SP DX — identyfikator Cabrillo 3.0 SPDXC według rejestru WWROF. Stacja polska nadaje literę województwa, zagraniczna numer od 001. Kategorie obejmują MOAB MIXED HP/LP, SOAB MIXED HP/LP/QRP, SOAB CW/PHONE HP/LP, SOTB MIXED, SOSB CW/PHONE i CHECKLOG. SOTB wymaga zadeklarowania trzech pasm, SOSB jednego; dodatkowe łączności pozostają w pliku. Organizator pokazuje też starszy format deklaracji CATEGORY z pasmami. [Regulamin SP DX 2026](https://spdxcontest.pzk.org.pl/2026/rules.php) · [Przykłady organizatora](https://spdxcontest.pzk.org.pl/2022/help-logs.php)
- PGA-TEST i PGA-DIGI — Cabrillo 2.0 z samym nagłówkiem CATEGORY, numer i kod gminy bez odstępu. RTTY i PSK mają oznaczenie RY. Regulaminy z przykładami logów są wymienione na początku tego pliku.

Opcjonalna sekcja `cabrillo` w RON zawiera `contest` (wartość nagłówka CONTEST), listę `required` (wymagane dane zgłoszenia), szerokość kolumny wymiany `exchange_width` i minimalną liczbę cyfr `serial_digits` oraz `zone_digits` (strefa CQ). `version` ustala wersję formatu, a `modes` oznaczenia emisji innych niż CW i SSB. Każda pozycja `categories` ma nazwę i mapę `headers`: pojedyncza wartość jest stała, kilka wartości daje wybór, pusty ciąg pozwala pominąć opcjonalny nagłówek. `bands` wymaga zadeklarowania tylu różnych pasm, a `tx_id` wymaga podania numeru nadajnika dla każdej łączności. Strony wymiany określa istniejąca sekcja `exchange`.

Pliki wzorcowe dla powyższych źródeł i edycji są w `crates/core/tests/fixtures/cabrillo/`. Są to syntetyczne zgłoszenia testowe z kompletnym nagłówkiem i wierszem QSO; pliki PGA zawierają łączności z przykładów w regulaminach. Opcja `soapbox_overlays` wskazuje nakładki kategorii wymagające komentarza operatora (np. rok urodzenia dla CQ WW YOUTH).
