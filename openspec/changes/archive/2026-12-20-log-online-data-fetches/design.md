# Projekt wpisów o pobieraniu danych z internetu

## Context

Zbiory CTY, Big CTY i pogody kosmicznej obsługuje wspólna pętla `online::run`. Pętla czeka do terminu z `next_fetch`, wywołuje wstrzyknięte pobieranie, a odpowiedź przekazuje do `online::attempt`. Ta funkcja odczytuje dane, zapisuje kopię `cache/<id>.json` i aktualizuje harmonogram. Dziś błąd zapisu kopii jest pomijany bez śladu. Kopie lokalne wczytuje start aplikacji (`cty::load_cached`, `cty::load_cached_big`, wczytanie pogody kosmicznej w `App::boot_with`), niezależnie od ustawienia pobierania. Pętla przy włączonym pobieraniu wczytuje kopię jeszcze raz, żeby ustawić harmonogram. `applog::add` można wywołać z dowolnego wątku: dopisuje wpis, wypisuje go na stderr i wybudza interfejs. Teksty są tłumaczone przez `tr!` według języka ustawionego przy starcie.

## Goals / Non-Goals

**Goals**

- Jeden spójny zestaw wpisów dla każdego zbioru online, z jednego miejsca w kodzie, aby nowe zbiory dostawały wpisy bez dodatkowej pracy.
- Wpis aktualizacji podaje to, co operator może sprawdzić: liczbę krajów i wydanie albo wartości K i SFI.
- Testy wpisów bez sieci, na wstrzykniętym pobieraniu.

**Non-Goals**

- Zmiana harmonogramu, ponawiania, limitów lub adresów.
- Wpisy o poszczególnych krokach pobrania Big CTY na poziomie INFO.
- Zapisywanie Dziennika na dysku.

## Decisions

### D1. Wpisy w pętli `online::run`

Pętla dodaje wpisy wokół jednej próby:

- przed pobraniem INFO `Pobieranie <nazwa zbioru>…`;
- po sukcesie INFO z opisem nowych wartości;
- po błędzie WARN z przyczyną i godziną UTC następnej próby z `next_fetch`.

`attempt` zwraca informację o nieudanym zapisie kopii. Pętla zgłasza go jako WARN, a nowe dane nadal trafiają do aplikacji.

Wpisy powstają w pętli, a nie w obsłudze komunikatów `Message::Cty` itp. Dzięki temu dotyczą też błędów, które nigdy nie docierają do aplikacji. Źródło wpisu to `online`.

Alternatywa: logowanie w `App::update` po odebraniu danych. Odrzucona, bo nie widzi prób ani błędów.

### D2. Opis zbioru w `Dataset`

`Dataset` dostaje pole `name` (nazwa dla operatora: „CTY”, „Big CTY”, „pogoda kosmiczna”) i funkcję `describe: fn(&T) -> String`, która opisuje dane w wpisie:

- CTY: „lista CTY zaktualizowana: N krajów, kopia zapisana”, przy czym liczbę krajów daje ponowny odczyt w `CtyList::parse`;
- Big CTY: to samo z identyfikatorem wydania, np. `bigcty-20261130`;
- pogoda kosmiczna: „K 3,0, SFI 145”, z czasami pomiarów w UTC.

Nazwa i opis są tłumaczone przez klucze ftl. Klucze są literałami w kodzie, zgodnie z testem `brak_nieuzywanych_kluczy`. Wpis zawiera tylko nazwę zbioru, wartości i adres domeny, bez danych użytkownika.

### D3. Wczytanie kopii przy starcie

Wpis INFO „wczytano kopię <nazwa> z <data UTC>” powstaje w funkcjach startowych wczytujących kopie, raz dla każdego zbioru, niezależnie od ustawienia pobierania. Uszkodzona kopia daje WARN „kopia <nazwa> jest nieczytelna”, a brak kopii daje INFO „brak kopii <nazwa>”. Ponowne wczytanie w pętli `run`, które służy tylko harmonogramowi, nie tworzy wpisu, żeby uniknąć duplikatów.

### D4. Poziomy

Próby i sukcesy są na poziomie INFO, zgodnie z życzeniem operatora, żeby były widoczne bez `--debug`. Kroki pobierania Big CTY (adres strony wydania, adres archiwum) są na poziomie DEBUG. Błędy są na poziomie WARN, a nie ERROR, bo program działa dalej na kopii.

## Risks / Trade-offs

- [Pogoda kosmiczna co 3 godziny i ponowienia po błędzie zwiększają liczbę wpisów] → Dziennik ma limit wpisów i filtr poziomu; ponowienia są rzadkie (5, 15, 30, 60 min…).
- [Teksty tłumaczone w wątku tła] → Język jest ustawiony przed startem subskrypcji; zmiana języka w trakcie dotyczy kolejnych wpisów.
- [Pętla zależy od `applog`] → `applog` jest globalny i bezpieczny wątkowo, a testy `online` sprawdzają wpisy przez `applog::with` i filtrują po unikalnym identyfikatorze zbioru testowego.
