# Projekt: ikonki stanu połączenia w oknie Cluster

## Context

- `cluster_window` rysuje dla każdego serwera pole wyboru z nazwą i napis ze stanem. Brak wpisu w `App::clusters` znaczy, że serwer jest wyłączony, a pozostałe stany podaje `ClusterStatus`.
- Pasek serwerów przewija się w poziomie.
- Program rysuje już inne elementy przez `canvas` iced, a dymki ma funkcja `tip` w `ui.rs`.

## Goals / Non-Goals

**Goals:**

- Stan czytelny bez rozróżniania kolorów i w obu wyglądach.

**Non-Goals:**

- Ogólny zestaw ikon programu.

## Decisions

### D1. Rysowanie na `canvas`

Mały element 12 × 12 px rysuje koło, okrąg albo trójkąt z wykrzyknikiem. Wykrzyknik to kreska i kropka, nie tekst.

Alternatywy:

- Znaki Unicode (`●`, `○`, `⚠`): czcionki systemów mają je w różnych rozmiarach, a `⚠` bywa kolorową emotikoną.
- Pliki SVG: wymagają włączenia kolejnej funkcji iced i nie biorą kolorów z motywu.

### D2. Kolory

Kolory zależą od motywu i pochodzą z funkcji w `style.rs`. Test sprawdza ich kontrast na tle okna w obu wyglądach, z progiem 3:1 dla elementów graficznych.

### D3. Stałe miejsce i dymek

Miejsce 12 px jest po nazwie każdego serwera, także wyłączonego, wtedy puste i bez dymka. Dymek używa dzisiejszych tekstów „łączenie…”, „połączony” i „brak połączenia, ponawiam”. Tekst „rozłączony” nie jest już potrzebny.

Bez animacji: wymagałaby ciągłego odświeżania okna, a przy zerwanej sieci łączenie może trwać długo.

## Risks / Trade-offs

- [Znaczenia ikonki trzeba się nauczyć] → dymek i opis w README.
- [Przy ponawianiu ikonka zmienia się na chwilę z trójkąta na okrąg] → to prawdziwy stan próby; dziś tak samo zmienia się napis.
