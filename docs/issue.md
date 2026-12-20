# Rozciągnięty tekst i złe podświetlanie menu na Windows z WARP

Stan: **otwarty**, przyczyna poza OxiLogiem (wgpu albo programowy DirectX 12). Znane obejście: `ICED_BACKEND=tiny-skia`.

## Objawy

Po otwarciu drugiego okna systemowego (np. „O programie”) tekst w oknie głównym rysuje się w złej skali:

- litery są rozciągnięte i przesunięte; przy oknie głównym 1332x725 i oknie „O programie” 516x439 około 2,6 raza w poziomie i 1,7 raza w pionie, czyli o stosunek rozmiarów obu okien;
- ramki, pola, tła i podświetlenia zostają na swoich miejscach, więc menu „źle się podświetla”: podświetlenie jest tam, gdzie powinno, a napis nie;
- poruszenie myszą ani zmiana rozmiaru okna nie pomagają;
- błąd zostaje także po zamknięciu drugiego okna, aż do ponownego uruchomienia programu;
- gdy drugie okno jest zapamiętane jako otwarte, błąd widać od razu po starcie.

## Kiedy występuje

| Środowisko | Wynik |
|---|---|
| Windows, prawdziwa karta graficzna, DirectX 12 | poprawnie |
| Windows, WARP („Microsoft Basic Render Driver”): pulpit zdalny, maszyna wirtualna, brak sterownika karty | **błąd** |
| Windows, WARP, `ICED_BACKEND=tiny-skia` | poprawnie |
| Windows, WARP, `WGPU_BACKEND=vulkan` | poprawnie, ale bez sterownika Vulkana iced prawdopodobnie i tak rysował przez tiny-skia; niepotwierdzone |
| macOS (Metal) | poprawnie |

Sprawdzono 20.12.2026 na Windows 10 Pro 19045 w sesji pulpitu zdalnego z kartami „Microsoft Remote Display Adapter” i „Podstawowa karta graficzna Microsoft”, skala 100% (96 DPI). OxiLog używał iced 0.14.0 (iced_wgpu 0.14.0, iced_winit 0.14.1), wgpu 27.0.1 i cryoglyph 0.1.0.

W sesji pulpitu zdalnego Windows domyślnie rysuje przez WARP, nawet gdy komputer ma prawdziwą kartę. Sprzętową kartę w RDP włącza zasada grupy „Use hardware graphics adapters for all Remote Desktop Services sessions”. To ważne przy pracy zdalnej z komputerem przy radiu.

## Jak odtworzyć

1. Uruchomić OxiLog na Windows przez pulpit zdalny albo w maszynie wirtualnej bez akceleracji grafiki.
2. Pomoc → O programie OxiLog.
3. Tekst okna głównego jest rozciągnięty, a menu podświetla się w złych miejscach.

## Co ustalono

Każde okno ma w iced_wgpu własny renderer (`iced_wgpu::Renderer`), a w nim własny bufor z rozdzielczością dla tekstu (`text_viewport`, `cryoglyph::Viewport` z osobnym buforem uniform i bind groupą). Prostokąty i obrazy też mają stan osobny dla każdego okna. Wspólne dla wszystkich okien są tylko:

- `cryoglyph::Cache`: potoki renderowania, układy bind group, sampler;
- tekstura z literami (`text::Pipeline::atlas`, `Arc<RwLock<cryoglyph::TextAtlas>>`), przycinana po narysowaniu każdego okna (`Engine::trim`, w kodzie iced z notatką `TODO: Provide window id (?)`).

Skala błędu (stosunek rozmiarów okien) wskazuje, że shader tekstu okna głównego czyta rozdzielczość z bufora drugiego okna. Z kodu iced i cryoglyph to nie wynika: każde okno aktualizuje swój bufor przez `queue.write_buffer` i przekazuje własną bind groupę przy rysowaniu. Na prawdziwej karcie błędu nie ma. Najbardziej prawdopodobna przyczyna to błąd w implementacji DirectX 12 przez WARP albo w obsłudze WARP przez wgpu, dotyczący bind group utworzonych z tego samego układu dla kilku powierzchni.

Nie znaleziono zgłoszenia o tym objawie w iced ani w wgpu. Podobne, ale inne:
- [Lucent-Obsidian#47](https://github.com/Ayoub-Yone/Lucent-Obsidian/issues/47): tekst glyphon na DX12 rysowany jako poziome paski;
- [protoagent#772](https://github.com/protoagent/protoagent/issues/772): iced dzieli jedną teksturę liter między wszystkie okna.

## Obejścia

- Uruchomić program z rysowaniem na procesorze (PowerShell):
  ```powershell
  $env:ICED_BACKEND = "tiny-skia"; .\oxilog.exe
  ```
  Przy WARP i tak rysuje procesor, więc nie ma straty wydajności.
- W sesji pulpitu zdalnego włączyć sprzętową kartę zasadą grupy (patrz wyżej).

## Rozpoznanie w Dzienniku

Zmiana `log-graphics-adapter` dodaje przy starcie wpis INFO z interfejsem grafiki i kartą. Wpis `Grafika: Dx12, karta: Microsoft Basic Render Driver` oznacza WARP i ten problem.

## Możliwe dalsze kroki

- Automatycznie przełączać na tiny-skia, gdy jedyną kartą jest WARP (wymaga zapytania wgpu o kartę przed startem iced).
- Przygotować minimalny przykład iced z dwoma oknami i zgłosić błąd do wgpu albo iced.
- Sprawdzić, czy błąd znika w nowszej wersji iced i wgpu.
