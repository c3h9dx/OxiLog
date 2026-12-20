# Źródła danych DXCC: CTY i Big CTY

OxiLog ustala kraj DXCC, kontynent i strefy CQ/ITU ze znaku według listy Country Files (Jim Reisert, AD1C, https://www.country-files.com/). Program korzysta z dwóch wariantów tej listy:

| Tryb pracy | Lista | Skąd pobierana | Kopia lokalna |
|---|---|---|---|
| Standard | Big CTY | najnowsze wydanie z kanału https://www.country-files.com/category/big-cty/feed/; z archiwum ZIP program bierze tylko `cty.csv` | `cache/big-cty.json` |
| Contest | CTY | https://www.country-files.com/cty/cty.csv | `cache/cty.json` |

Big CTY ma ten sam format co CTY, ale zawiera dużo więcej pełnych znaków (wyjątków). Przykład: `OR4TN` w CTY to Belgia (prefiks `OR`), a w Big CTY to Antarktyda, bo stacja pracuje z bazy w Antarktydzie. Zawody korzystają z CTY, tej samej listy, z której program dotąd liczył mnożniki.

Lista nie ma ręcznego przełącznika. Wybór wynika z trybu pracy: wejście w zawody (Zawody → Tryb Contest, także przywrócenie sesji przy otwarciu logu) przełącza na CTY, a wyjście z zawodów z powrotem na Big CTY.

## Pobieranie i kopie

- Gdy w Ustawieniach jest włączone „Pobieraj dane z internetu”, obie listy są pobierane w tle co 7 dni, każda według własnego harmonogramu. Błąd jednej nie wpływa na drugą.
- Big CTY jest pobierana w trzech krokach: kanał wydań, strona najnowszego wydania i archiwum `bigcty-RRRRMMDD.zip`. Każdy adres musi być pod `https://www.country-files.com/`. Odpowiedzi mają limit rozmiaru (strony 2 MiB, archiwum 8 MiB, rozpakowany `cty.csv` 4 MiB), a rozpakowany plik musi mieć zgodną sumę CRC.
- Nowa wersja zastępuje kopię tylko wtedy, gdy da się z niej odczytać listę krajów (co najmniej 300). Przy błędzie sieci albo uszkodzonym pliku zostaje ostatnia poprawna kopia, a pobranie jest ponawiane po 5, 15, 30 i 60 minutach, potem rzadziej.
- Kopia Big CTY zapisuje też identyfikator wydania, np. `bigcty-20261130`.
- Po wyłączeniu pobierania program nic nie pobiera i korzysta tylko z kopii lokalnych.
- Dotychczasowa kopia `cache/cty.json` działa bez zmian. Kopia Big CTY powstaje po pierwszym udanym pobraniu, więc po aktualizacji programu bez dostępu do internetu Big CTY jest niedostępna, dopóki pobranie się nie uda. CTY nadal działa w trybie Contest.

## Brak listy

Program nie zastępuje brakującej listy drugą. Gdy w trybie Standard nie ma poprawnej kopii Big CTY:

- okno DXCC pokazuje „Lista krajów: Big CTY – niedostępna w tym trybie (brak poprawnej kopii)”;
- QSO zapisuje się bez kraju, kontynentu i stref. Można je uzupełnić później poleceniem Log → Przelicz DXCC albo ręcznie w Edycji QSO.

Tak samo działa tryb Contest bez kopii CTY. W zawodach, których wymiana zależy od kraju, New QSO dodatkowo ostrzega o braku listy i używa domyślnego wariantu wymiany.

## Co korzysta z aktywnej listy

Z listy bieżącego trybu korzystają: podgląd i zapis New QSO, okno DXCC, Mapa (środek kraju bez lokatora), oznaczenia nowości w Clusterze i na Band Mapie, wyróżnienia i zapis QSO z WSJT-X, pula krajów w oknie Dyplomy oraz polecenie Log → Przelicz DXCC. Przeliczenie używa jednej listy przez cały przebieg, tej z chwili jego rozpoczęcia.

Funkcje zawodów (mnożniki, punkty, wymiana, oznaczenia spotów w Contest) zawsze korzystają z CTY. Pobranie nowego wydania Big CTY w czasie zawodów zapisuje kopię, ale nie zmienia wyników zawodów.

Import ADIF zachowuje kraj i strefy zapisane w pliku.

## Wcześniej zapisane QSO

Kraj, kontynent i strefy są zapisywane w QSO w chwili zapisu. Zmiana trybu ani aktualizacja listy nie zmienia już zapisanych QSO. Statystyki DXCC i Dyplomy liczą się z pól zapisanych w logu. Polecenie Przelicz DXCC uzupełnia tylko QSO bez kraju.

## Okno DXCC i Dziennik programu

- Okno DXCC pokazuje na górze nazwę listy bieżącego trybu: „Lista krajów: Big CTY” albo „Lista krajów: CTY”. Etykieta jest widoczna także przy pustym znaku i przy znaku spoza listy. Po zmianie trybu etykieta i wynik dla wpisanego znaku zmieniają się od razu. Wiersz „Country Files: …” pod wynikiem opisuje regułę dopasowania znaku, jak dotąd.
- Pobieranie list ma wpisy ze źródłem `online`. Przed każdą próbą jest INFO, np. `Pobieranie: Big CTY`. Po sukcesie jest INFO z liczbą krajów, np. `Zaktualizowano CTY: 340 krajów; kopia zapisana` albo `Zaktualizowano Big CTY: wydanie bigcty-20261130, 340 krajów; kopia zapisana`. Po błędzie jest WARN z przyczyną i czasem następnej próby. Przy starcie jest wpis o wczytanej kopii (z datą pobrania), jej braku albo nieczytelnej kopii. Kroki pobierania Big CTY są na poziomie DEBUG (`--debug`).
- Każda zmiana źródła dodaje do Dziennika programu (i na konsolę) jeden wpis INFO, np. `Źródło DXCC: Big CTY → CTY (tryb Contest)`. Gdy nowa lista jest niedostępna, wpis kończy się informacją „lista Big CTY jest niedostępna”. Pobranie nowego wydania tej samej listy nie tworzy wpisu.

## Pomiar czasu wyszukiwania

Test `porownanie_cty_big_cty` w `crates/core/src/dxcc.rs` porównuje obie listy na przypiętych plikach z `crates/core/testdata`:

- `cty.csv`: CTY z 30 listopada 2026 (CTY-3639), nota w `cty.LICENSE.txt`;
- `big-cty.csv`: `cty.csv` z archiwum `bigcty-20261130.zip`, nota w `big-cty.LICENSE.txt`.

Uruchomienie:

```
cargo test -p oxilog-core --release porownanie_cty_big_cty -- --ignored --nocapture
```

Test wczytuje obie listy przed pomiarem, robi rozgrzewkę, a potem 7 naprzemiennych serii po 100 000 wyszukiwań na listę. Zestaw 16 znaków zawiera trafienia po prefiksie, pełne znaki (np. `OR4TN`), znaki łamane, `/MM` i znaki spoza listy. Wynik podaje dla każdej listy medianę czasu serii, czas na znak i liczbę trafień, a także znaki, którym listy przypisują różne kraje. Każda mediana musi być poniżej 0,1 s (kryterium okna DXCC). Przykładowy wynik (wersja release; czasy zależą od komputera):

```
CTY      mediana 100000 wyszukiwań: 22.209ms (222 ns na znak), trafienia: 87500
Big CTY  mediana 100000 wyszukiwań: 22.661417ms (227 ns na znak), trafienia: 87500
znaki z różnym krajem: ["OR4TN"]
```
