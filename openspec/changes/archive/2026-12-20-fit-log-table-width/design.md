# Design

## Context

- `table.rs` rysuje tabelę Log i Last QSO z kolumnami o stałych szerokościach `WIDTHS` (12 kolumn, razem 1073 px). Nagłówek i wiersze mają szerokość `Length::Fixed(total)` i są w przewijaniu poziomym z `width(Fill)`, więc w szerszym oknie na prawo od tabeli zostaje puste tło.
- Wiersze są wirtualizowane (rysowane tylko widoczne, reszta to odstępy); przewijanie pionowe zgłasza przesunięcie przez `Message::Scrolled`.
- Specyfikacja: `specs/log-view/spec.md`.

## Goals / Non-Goals

**Goals:**
- Tabela bez pustego pasa w każdym rozmiarze okna i ramki, w obu trybach okien.
- Rozdział szerokości jako czysta funkcja z testami.

**Non-Goals:**
- Zmiana szerokości kolumn myszą i zapamiętywanie szerokości.

## Decisions

### D1. Dostępna szerokość z `responsive`

Tabela jest owinięta w `iced::widget::responsive`, który podaje rozmiar obszaru. Z jego szerokości (pomniejszonej o szerokość pionowego paska przewijania, żeby ostatnia kolumna nie wchodziła pod pasek) liczone są szerokości kolumn przy każdym rysowaniu. Zmiana rozmiaru okna albo ramki daje nowe rysowanie, więc bez dodatkowej obsługi zdarzeń.

### D2. Rozdział nadwyżki proporcjonalnie

`column_widths(available: f32) -> [f32; 12]`: gdy `available <= suma(WIDTHS)`, zwraca `WIDTHS`; w przeciwnym razie każdą szerokość mnoży przez `available / suma`, a różnicę z zaokrągleń dodaje do ostatniej kolumny, żeby suma była dokładnie równa `available`. Proporcjonalnie, bo zachowuje dotychczasowe proporcje kolumn i jest przewidywalne.

- Alternatywa: cała nadwyżka do ostatniej kolumny (Profil QSO). Odrzucona: bardzo szeroka jedna kolumna przy wąskich pozostałych; czas UTC i znak też zyskują na szerokości.

### D3. Przewijanie poziome bez zmian

Gdy szerokości są podstawowe, układ jest identyczny z dzisiejszym (stała suma w przewijaniu poziomym). Gdy tabela wypełnia okno, przewijanie poziome nie ma czego przewijać i pasek się nie pokazuje.

## Risks / Trade-offs

- [Szerokość paska przewijania różni się między systemami i motywami] → Stała odjęta od szerokości (szerokość domyślnego paska iced); sprawdzenie wzrokowe, że ostatnia kolumna nie wchodzi pod pasek.
- [Przeliczanie szerokości przy każdym rysowaniu] → 12 mnożeń; bez wpływu na wydajność listy.

## Open Questions

Brak.
