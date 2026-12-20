# Projekt techniczny nawigacji w oknie Operator

## Context

`ui.rs::operator_dialog` rysuje przyciski ze znanych operatorów i opcjonalny przycisk „brak operatora”. To ostatnia warstwa modalna w głównym oknie także w trybie wielookienkowym. Przyciski wysyłają `OpChoose`, a pole nowego znaku wysyła `OpSubmit` po Enterze. `app.rs` odbiera surowe zdarzenia klawiatury wraz z identyfikatorem okna i informacją o przechwyceniu przez widżet. Obecnie Enter może też otwierać wybrany spot. Odpowiedź `Reply::Session` aktualizuje stan sesji i zamyka okno po przyjęciu wyboru.

## Goals / Non-Goals

**Goals**

- Jedna lista opcji i jedna ścieżka zatwierdzania dla myszy i klawiatury.
- Zatwierdzanie klawiaturą działa także przy fokusie w polu tekstowym oraz na długiej liście.

**Non-Goals**

- Zmiana API sesji w rdzeniu i przechowywanie preferowanego operatora.
- Zmiana otwierania okna, blokady anulowania lub kolejności listy.

## Decisions

### Stan wyróżnienia

Trzymać przy stanie dialogu w `LogState` opcjonalną wyróżnioną pozycję jako wartość operatora, z rozróżnieniem wyróżnionego „brak operatora” i braku wyróżnienia. Użyć wspólnej listy pozycji dla nawigacji i renderowania. Obecna kolejność `log.operators` zostaje zachowana, a „brak operatora” zostaje ostatni, gdy sesja go dopuszcza. Wartość pozwala zachować wyróżnienie po wczytaniu listy, jeśli dana opcja istnieje nadal. Gdy opcja zniknie, skasować wyróżnienie. Po zamknięciu dialogu i zmianie logu stan wyróżnienia wraca do pustego. Indeks jest potrzebny tylko do wyliczenia sąsiada na aktualnej liście, bo po odświeżeniu mógłby wskazać inny znak.

### Obsługa zdarzeń i zatwierdzenie

Ograniczyć obsługę nowych klawiszy do identyfikatora okna głównego i stanu `session.operator_pending()`. Użyć konwencji `modifiers.command()` z istniejących skrótów i obsłużyć strzałki w ścieżce klawiatury przed akcjami widoku pod modalem. Zwykłe strzałki zachowują obsługę widżetu. Zdarzenie Enter z pola tekstowego oraz Enter z dialogu bez fokusu w polu mają wskazywać tę samą akcję zatwierdzania. Wykorzystać informację o przechwyceniu Entera, żeby akcja pola i ścieżka surowego zdarzenia nie wysłały dwóch komunikatów. Gdy pole ma fokus, jego akcja zatwierdzania stosuje ten sam priorytet wyróżnionej pozycji. Obsługa dialogu ma pierwszeństwo przed akcją wybranego spotu i akcjami formularza QSO pod modalem.

Oddzielić akcję Enter od kliknięcia przycisku obok pola nowego znaku. Przyciski listy nadal kierować do `OpChoose`, przycisk pola zatwierdza wpisany znak, a komunikat Enter wybiera wyróżnienie lub wartość pola. Wszystkie potwierdzenia korzystają z `Request::ChooseOperator`. Blokować ponowne wysłanie wyboru podczas oczekiwania na odpowiedź tego żądania, a po błędzie odblokować ponowienie bez utraty treści pola. Aktualizacja listy znanych operatorów pozostaje w istniejącym przepływie. `OpNew` czyści wyróżnienie. Rozdzielenie źródeł komunikatów na wejściu pozwala zachować intencję kliknięcia i wspólną walidację po stronie sesji.

### Widoczność wyboru

Wyróżnioną pozycję pokazać stylem przycisku zgodnym z motywem. Tylko listę opcji objąć przewijaniem o ograniczonej wysokości, aby pole nowego znaku i przycisk zatwierdzenia pozostały widoczne. Po zmianie wyróżnienia zlecić przewinięcie tylko wtedy, gdy jest potrzebne do odsłonięcia pozycji. Nie przenosić automatycznie fokusu z pola wpisywania na przyciski listy. Zostawienie fokusu w polu umożliwia rozpoczęcie wpisywania nowego znaku bez dodatkowego klawisza.

## Risks / Trade-offs

- [Pole tekstowe przechwytuje Enter, a subskrypcja widzi także surowe zdarzenie] → Sprawdzić jedno wysłanie zmiany operatora z fokusem w polu i poza nim oraz przy powtórzeniu klawisza.
- [Okno systemowe Log lub Cluster ma fokus] → Filtrować zdarzenia po identyfikatorze okna głównego i sprawdzić oba tryby układu.
