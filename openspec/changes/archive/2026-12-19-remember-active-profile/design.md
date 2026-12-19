# Design

## Context

- Ustawienia tej kopii programu: `Settings` w `crates/app/src/settings.rs`, zapis w `store.rs` do `<katalog danych>/hlog/settings.ron` przez `ron::ser::to_string_pretty` (wcięcia, jedno pole na wiersz), zapis atomowy. `#[serde(default)]` na `Settings`, więc brakujące pola dostają wartości domyślne.
- Aktywny profil żyje w `Session` rdzenia (`active_profile`), zmienia go `Request::SetActiveProfile`, a aplikacja dostaje `Reply::Session`. Dziś po otwarciu logu jest `None`; jedynym automatem jest aktywacja pierwszego utworzonego profilu (`state.rs`, `Kind::ProfileCreated`).
- Log ma stały identyfikator `LogInfo.log_id` (UUID z `log_meta`), niezależny od ścieżki pliku.

## Goals / Non-Goals

**Goals:**
- Po otwarciu logu aktywny jest profil używany ostatnio w tej kopii programu z tym logiem.
- Bez zmian w rdzeniu i bazie.

**Non-Goals:**
- Zmiana formatu ustawień albo podział pliku (użytkownik uznał RON za wystarczający).
- Pamiętanie innych rzeczy per log (np. filtrów okna Log).

## Decisions

### D1. Klucz: identyfikator logu, nie ścieżka

`Settings.last_profiles: BTreeMap<Uuid, Uuid>` (log → profil). Identyfikator logu przeżywa przeniesienie i zmianę nazwy pliku, a kopia pliku logu (ten sam `log_id`) dzieli zapamiętany profil, co jest pożądane, bo ma te same profile.
- `BTreeMap` daje stałą kolejność w pliku, więc zapis nie zmienia pliku bez potrzeby.
- Wpis dla logu, którego już nie ma, zostaje (kilkadziesiąt bajtów); sprzątanie poza zakresem.
- Alternatywa: ścieżka pliku jako klucz. Odrzucona, bo gubi profil po przeniesieniu logu.

### D2. Zapis przy każdej zmianie aktywnego profilu

Przy `Reply::Session` z innym aktywnym profilem niż dotąd aplikacja ustawia `last_profiles[log_id]` i oznacza ustawienia do zapisu istniejącym mechanizmem (`save_pending`). Zmiana na brak profilu (usunięcie aktywnego profilu) usuwa wpis. Obejmuje to wybór w New QSO, w Ustawieniach i aktywację pierwszego utworzonego profilu.

### D3. Aktywacja po wczytaniu profili

Po `Reply::Opened` aplikacja i tak wczytuje listę profili (`ListProfiles`). Przy pierwszej odpowiedzi `Reply::Profiles` po otwarciu logu, gdy `last_profiles` ma wpis dla tego logu, profil jest na liście, a sesja nie ma aktywnego profilu, aplikacja wysyła `SetActiveProfile`. Sprawdzenie listy daje zachowanie ze scenariusza „Usunięty profil” bez błędu z rdzenia. Flaga `restore_profile` w `OpenLog` pilnuje, żeby działo się to tylko raz na otwarcie.
- Alternatywa: przekazanie profilu w `Request::Open` i aktywacja w rdzeniu. Odrzucona, bo zmienia API rdzenia dla czysto lokalnej preferencji aplikacji.

### D4. Operator i multi-op

Aktywacja profilu nie dotyka operatora (`Session::set_active_profile` zmienia tylko profil), więc w trybie multi-op okno wyboru operatora pojawia się jak dotąd.

## Risks / Trade-offs

- [Druga kopia programu usuwa profil, a pierwsza ma go aktywnego] → Zachowanie bez zmian względem dziś; po ponownym otwarciu logu D3 nie znajdzie profilu i zostawi brak aktywnego.
- [Ręczna edycja pliku z błędem składni daje ustawienia domyślne (obecne zachowanie `load_from`)] → Bez zmian w tej zmianie; README opisuje, że uszkodzony plik oznacza ustawienia domyślne, a kopia jest dobrym pomysłem przed ręczną edycją.
