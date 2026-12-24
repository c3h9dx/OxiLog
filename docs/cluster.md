# DX Cluster: formaty spotów i dane, które z nich pochodzą

OxiLog łączy się z serwerami DX Cluster przez telnet i czyta trzy formaty spotów: zwykły tekst (DX), CC11 i JSON. Obsługę okna Cluster opisuje [README](../README.md#dx-cluster). Ten plik opisuje, czym różnią się formaty, jak program je włącza i skąd bierze dane pokazywane w dymku spotu.

## Wybór formatu

W Ustawieniach na karcie Cluster każdy serwer ma pole „Format spotów”. Po każdym zalogowaniu program wysyła polecenie, które włącza wybrany format, a potem polecenia z pola „Polecenia po zalogowaniu” (domyślnie `sh/dx 5`).

| Wybór | Wysyłane polecenie | Gdzie działa |
|---|---|---|
| DX | żadne: od zwykłego tekstu zaczyna się każde połączenie | wszędzie |
| CC11 (domyślnie) | `set/ve7cc` | DXSpider, GoCluster |
| JSON | `SET JSON ON VERSION 1` | tylko GoCluster |

Zmiana wyboru działa od następnego połączenia.

Wybór mówi tylko, o co program prosi. Wszystkie trzy formaty program rozpoznaje sam i czyta przez cały czas, po początku linii: `DX de`, `CC11^` albo `["`. Dymek nad nazwą połączonego serwera podaje format ostatniego odebranego spotu.

**Serwer nie zna wybranego formatu.** Odpowiada wtedy błędem, który widać w konsoli, i dalej wysyła zwykły tekst. Program nie próbuje innego formatu, więc dla serwera DXSpider lepiej wybrać CC11 niż JSON.

**`set/ve7cc` w polu poleceń.** Wcześniejsza wersja miała w tym polu `set/ve7cc\nsh/dx 5`, a zapisana wartość zostaje. Usuń z niej `set/ve7cc`: przy wyborze DX i tak włączyłoby CC11, a przy JSON serwer odpowie na nie odmową. Przy CC11 niczego nie zmienia.

## Ten sam spot w trzech formatach

Zwykły tekst:

```
DX de K1ABC:     14025.0  W1AW         CW 18 dB CQ                    2213Z
```

CC11 (jedna linia, 20 pól rozdzielonych znakiem `^`):

```
CC11^14025.0^W1AW^14-Nov-2023^2213Z^CW 18 dB CQ^K1ABC^291^291^W1NODE^8^5^8^5^CT^MA^United States^United States^FN31^FN42
```

JSON (jedna linia):

```
["s",42,"1700000000000000000",14025.00,null,"20m","CW","source_explicit",18,"CQ",["24 WPM"],[],"RBN","W1NODE",false,false,"V",87,["W1AW",291,"United States","NA",5,8,"CT","FN31",false,"FN",2],["K1ABC",291,"United States","NA",5,8,"MA","FN42",false,"FN",2],false,"HIGH",">",45,"band_mode"]
```

Kolejność pól CC11: częstotliwość w kHz, znak DX, data, godzina, komentarz, zgłaszający, numery krajów DX i zgłaszającego, węzeł, strefy ITU i CQ stacji DX, strefy ITU i CQ zgłaszającego, stany, nazwy krajów i lokatory (po dwa: DX i zgłaszający).

Kolejność pól JSON podaje sam serwer: po włączeniu formatu przysyła dwa rekordy `schema` z nazwami pól spotu i stacji. Program czyta pola po nazwach, więc nowe pola w następnych wersjach serwera nie psują odbioru.

## Dane w każdym formacie

| Dane | DX | CC11 | JSON |
|---|---|---|---|
| znak DX, zgłaszający, częstotliwość, godzina | tak | tak | tak |
| data | nie, przyjmowana z bieżącej | tak | tak |
| komentarz | zwykle skrócony do ok. 30 znaków | pełny | pełny, bez emisji i raportu |
| emisja | tylko w komentarzu | tylko w komentarzu | osobne pole z pochodzeniem |
| lokator zgłaszającego | czasem | tak | tak |
| lokator DX, stany, kraje, strefy CQ i ITU, węzeł | nie | tak | tak |
| kontynent | nie | nie | tak |
| człowiek albo automat, źródło spotu, radiolatarnia | nie | nie | tak |
| raport i prędkość CW w osobnych polach | nie | nie | tak |
| pewność znaku, ocena propagacji | nie | nie | tak |
| programy (POTA, SOTA…), częstotliwość zmierzona, miejsce w Club Log | nie | nie | tak |

Serwer może nie znać części tych danych. Dymek spotu pomija wtedy cały wiersz.

Kraj, kontynent i strefy program bierze z własnej listy krajów, a z danych serwera tylko wtedy, gdy jej nie ma. Referencję SOTA odczytuje z komentarza w każdym formacie. Gdy ten sam spot przychodzi z kilku serwerów, program uzupełnia brakujące dane w jednym wierszu.

Lokator ze znakiem „≈” serwer wyliczył, zamiast dostać go od stacji. W CC11 GoCluster pisze taki lokator małymi literami, a w JSON oznacza go osobnym polem.

## Skąd program zna emisję

Program sprawdza kolejno:

1. nazwę emisji w komentarzu, np. `CW` albo `FT8`;
2. emisję podaną przez serwer w JSON, jeśli można jej ufać;
3. typowe częstotliwości FT8 i FT4;
4. segment pasma z karty Pasma i emisje.

GoCluster ustala emisję także wtedy, gdy nikt jej nie podał, i w polu `modeProv` pisze, skąd ją ma:

| `modeProv` | Znaczenie | Co robi program | Dopisek w dymku |
|---|---|---|---|
| `comment_explicit` | była w komentarzu | przyjmuje | brak |
| `source_explicit` | podało ją źródło spotu | przyjmuje | „podana przez źródło” |
| `recent_evidence` | z niedawnych spotów | przyjmuje | „z niedawnych spotów” |
| `digital_guard`, `regional_…` | serwer zgadł z częstotliwości | pomija i ustala sam | „z częstotliwości” |
| brak (odpowiedź na `sh/dx`) | nie wiadomo | przyjmuje emisję od automatu oraz każdą inną niż CW i fonia; resztę ustala sam | brak albo „z częstotliwości” |

Dzięki temu o spocie bez emisji decydują Twoje granice pasm, takie same w każdym formacie, a ich zmiana działa od razu.

Emisję cyfrową, której program nie zna z nazwy (np. `PSK`), pokazuje jako DIGI.

## Oceny w dymku spotu (tylko JSON)

**Pewność znaku** mówi, jak dobrze inne zgłoszenia potwierdzają odebrany znak. W nawiasie jest procent, jeśli serwer go podał.

| Litera GoClustera | Dymek |
|---|---|
| `?` | słabo potwierdzony |
| `S` | częściowo potwierdzony |
| `P` | potwierdzony |
| `V` | dobrze potwierdzony |
| `C` | poprawiony przez serwer |
| `B` | poprawka serwera odrzucona |

**Propagacja** to ocena serwera dla drogi między Tobą a stacją DX.

| Klasa GoClustera | Dymek |
|---|---|
| `HIGH` | dobra |
| `MEDIUM` | średnia |
| `LOW` | słaba |
| `UNLIKELY` | mało prawdopodobna |
| `CLOSED` | zamknięta |
| `INSUFFICIENT` | brak wiersza: serwer ma za mało danych |

**Raport** ma jednostkę dB, gdy pochodzi z RBN, FT8, FT4 albo PSKReporter. W innych spotach to sama liczba, bo może być raportem RST.

**Club Log** to miejsce na liście poszukiwanych: ogółem albo na paśmie i w emisji spotu.

Odpowiedź na `sh/dx` nie ma pochodzenia emisji, procentu pewności ani oceny propagacji. Mają je tylko bieżące spoty.

## Ustawienia konta na GoClusterze

Część danych zależy od ustawień Twojego konta na serwerze. Program ich nie zmienia; wpisz polecenia raz w konsoli okna Cluster.

| Polecenie | Po co |
|---|---|
| `SET GRID KN09` | Twój lokator; bez niego serwer nie oceni propagacji |
| `SET NOISE SUBURBAN` | poziom zakłóceń u Ciebie: `QUIET`, `RURAL`, `SUBURBAN`, `URBAN` albo `INDUSTRIAL` |
| `SET CWSPEED ON` | prędkość CW ze spotów RBN |
| `SHOW SETTINGS` | pokazuje bieżące ustawienia |

## Konsola w trybie JSON

Konsola pokazuje odpowiedzi serwera, powiadomienia i komunikaty (np. WWV) jako zwykły tekst, a spot jako jedną linię `DX de …` z pełnym komentarzem. Powitanie, opisy układu i podtrzymanie połączenia są pominięte. Rekord, którego program nie zna albo nie może odczytać, konsola pokazuje w całości.

## Źródła

Układ CC11 pochodzi z kodu DXSpidera i dokumentacji GoClustera, a układ JSON z dokumentacji i kodu GoClustera (`telnet/README.md`, stan z 23 grudnia 2026).
