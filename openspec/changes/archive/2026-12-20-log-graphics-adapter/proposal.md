# Propozycja wpisu o karcie graficznej w Dzienniku

## Why

Na Windows z programowym DirectX 12 (WARP, „Microsoft Basic Render Driver”, np. w sesji pulpitu zdalnego albo bez sterownika karty) tekst okna głównego rysuje się w złej skali po otwarciu drugiego okna systemowego. Na zwykłej karcie graficznej tego problemu nie ma. Ustalenie, że program rysował przez WARP, wymagało osobnego śledztwa, bo ani Dziennik, ani konsola nie mówią, jakiej karty i jakiego interfejsu grafiki program używa. iced zapisuje wybraną kartę przez bibliotekę `log`, której OxiLog nie zbiera.

## What Changes

- Po otwarciu okna głównego OxiLog dodaje do Dziennika jeden wpis INFO z interfejsem grafiki (np. `Dx12`, `Vulkan`, `Metal`, `Gl`, `tiny-skia`) i nazwą karty graficznej (np. `NVIDIA GeForce RTX 3060`, `Microsoft Basic Render Driver`, `CPU`).
- Wpis widać także na konsoli, jak każdy wpis Dziennika.
- Program nie zmienia sposobu rysowania. Nie wykrywa WARP i sam nie przełącza się na tiny-skia. Operator może to zrobić zmienną `ICED_BACKEND=tiny-skia`.
- Problem z WARP jest opisany w `docs/issue.md`.

## Capabilities

### New Capabilities

### Modified Capabilities

- `app-log`: nowe wymaganie: wpis o interfejsie grafiki i karcie graficznej przy starcie.

## Impact

- `Cargo.toml` (workspace): cecha `sysinfo` w zależności `iced`, nowa zależność pośrednia `sysinfo` 0.33.
- `crates/app/src/app.rs`: zadanie po otwarciu okna głównego i obsługa odpowiedzi.
- `crates/app/locales/pl.ftl`, `en.ftl`: treść wpisu.
- `openspec/specs/app-log/spec.md`: nowe wymaganie.
