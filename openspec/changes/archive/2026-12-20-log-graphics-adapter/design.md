# Design: wpis o karcie graficznej w Dzienniku

## Context

Powód zmiany opisuje proposal.md (Why); wymagania są w `specs/app-log/spec.md`.

iced 0.14 wybiera sposób rysowania raz, przy tworzeniu pierwszego okna: najpierw wgpu, a gdy się nie uda, tiny-skia. Zmienna `ICED_BACKEND` może to wymusić. Wewnątrz wgpu wybierany jest interfejs (Dx12, Vulkan, Metal, Gl) i karta. WARP to dla wgpu zwykła karta interfejsu Dx12. iced podaje wynik w `compositor::Information { adapter, backend }`:

- wgpu: `adapter` = `AdapterInfo::name`, `backend` = `format!("{:?}", AdapterInfo::backend)` (`Dx12`, `Vulkan`, `Metal`, `Gl`);
- tiny-skia: `adapter` = `"CPU"`, `backend` = `"tiny-skia"`.

Program odczytuje to przez `iced::system::information()`, które działa tylko z cechą `sysinfo` iced. iced_winit obsługuje to zadanie tylko wtedy, gdy istnieje już kompozytor, czyli po utworzeniu pierwszego okna (`iced_winit-0.14.1/src/lib.rs`, `system::Action::GetInformation`). Wcześniej kanał odpowiedzi jest porzucany, a zadanie kończy się bez wyniku i bez błędu.

## Goals / Non-Goals

**Goals:**
- Jeden wpis INFO z interfejsem grafiki i nazwą karty, dostępny w Dzienniku i na konsoli przy każdym uruchomieniu.

**Non-Goals:**
- Automatyczne przełączanie na tiny-skia po wykryciu WARP albo innej karty programowej.
- Wpisy o systemie operacyjnym, procesorze i pamięci, choć `system::Information` je podaje.
- Zbieranie logów biblioteki `log` z iced i wgpu do Dziennika.

## Decisions

### D1. Źródło: `iced::system::information()` z cechą `sysinfo`

Program dostaje dokładnie tę kartę, której iced użył do okien, bez własnego odpytywania wgpu.

Rozważone alternatywy:
- Własne zapytanie przez `wgpu` na początku `main()`: wymaga bezpośredniej zależności `wgpu` w tej samej wersji co iced. Własne `request_adapter` może też wybrać inną kartę niż iced (inne opcje, inne zmienne środowiskowe), więc wpis mógłby wprowadzać w błąd. Ta droga ma sens dopiero przy automatycznym przełączaniu na tiny-skia, które jest poza zakresem.
- Zbieranie logów `log` z iced (`Selected: AdapterInfo {...}`): wymaga własnej implementacji `log::Log`, filtrowania i przetwarzania tekstu z Debug. Postać tego tekstu nie jest stabilna.

Koszt: zależność pośrednia `sysinfo` 0.33. `system_information` odczytuje też procesy i pamięć (`System::new_all`) w osobnym wątku, raz na uruchomienie, bez wpływu na wątek interfejsu.

### D2. Zapytanie po otwarciu okna głównego

`boot_with` łączy zadanie otwarcia okna głównego z zapytaniem: `open` → `system::information()` → `Message::GraphicsInfo { backend, adapter }`. Dzięki temu w chwili zapytania kompozytor już istnieje (Context). Zapytanie wysłane równolegle z `window::open` mogłoby trafić przed utworzeniem kompozytora i po cichu przepaść.

Wiadomość niesie tylko dwa napisy, a nie całe `system::Information`. Wtedy test łatwo ją zbudować, a w `Message` nie trafiają dane, których program nie używa (procesy, pamięć).

Okna otwierane później (`sync_windows`) nie wysyłają zapytania, więc wpis powstaje raz na uruchomienie.

### D3. Treść wpisu

Wpis INFO, źródło `app`, klucz `log-graphics`:
- pl: `Grafika: { $backend }, karta: { $adapter }`
- en: `Graphics: { $backend }, adapter: { $adapter }`

Napisy z iced trafiają do wpisu bez zmian, np. `Grafika: Dx12, karta: Microsoft Basic Render Driver`. Nazwa karty nie jest daną poufną.

## Risks / Trade-offs

- [iced w następnej wersji zmieni warunek obsługi `GetInformation`] → Test wiadomości `GraphicsInfo` nie zależy od iced. Ręczne sprawdzenie wpisu po starcie jest w tasks.
- [Nazwa karty bywa pusta albo ogólna, np. przy niektórych sterownikach Gl] → Wpis pokazuje to, co podał iced. Brak automatycznych decyzji na tej podstawie (Non-Goals) sprawia, że nie jest to błąd.
- [`sysinfo` wydłuża kompilację i zwiększa rozmiar programu] → Do przyjęcia. Gdyby stało się problemem, D1 można zastąpić własnym zapytaniem wgpu bez zmiany specyfikacji.
