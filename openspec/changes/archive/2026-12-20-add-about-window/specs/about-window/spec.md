# Okno informacji o programie

## Purpose

Okno pozwala operatorowi odczytać nazwę i wersję uruchomionego programu oraz obejrzeć grafikę dopasowaną do jego wyglądu.

## ADDED Requirements

### Requirement: Informacje o uruchomionym wydaniu

OxiLog SHALL udostępniać z menu osobne okno „O programie OxiLog” w obu trybach okien, także bez otwartego logu. Okno MUST wyświetlać nazwę „OxiLog” i numer wersji uruchomionego wydania jako czytelny tekst.

#### Scenario: Sprawdzenie wersji po uruchomieniu

- **GIVEN** użytkownik uruchomił OxiLog bez otwierania logu
- **WHEN** wybiera w menu polecenie „O programie OxiLog”
- **THEN** widzi jedno okno z nazwą OxiLog i wersją zgodną z uruchomionym wydaniem

### Requirement: Grafika zgodna z wyglądem okna

Okno SHALL wyświetlać cały obraz z zachowaniem proporcji, używając `assets/jasny.png` dla jasnego wyglądu oraz `assets/ciemny.png` dla ciemnego. Zmiana efektywnego wyglądu MUST od razu aktualizować grafikę w otwartym oknie.

#### Scenario: Ręczna zmiana wyglądu

- **GIVEN** w jasnym wyglądzie okno pokazuje `assets/jasny.png`
- **WHEN** użytkownik wybiera ciemny wygląd OxiLog
- **THEN** to samo okno pokazuje `assets/ciemny.png` wraz z nazwą i wersją

#### Scenario: Wygląd systemowy

- **GIVEN** wybrano wygląd System, system jest ciemny i okno pokazuje `assets/ciemny.png`
- **WHEN** system przechodzi na jasny wygląd
- **THEN** otwarte okno pokazuje `assets/jasny.png`

### Requirement: Stały rozmiar i miękkie krawędzie grafiki

Okno „O programie OxiLog” SHALL mieć stały rozmiar 500 × 400 jednostek logicznych. Grafika MUST stopniowo przechodzić w tło okna przy wszystkich czterech krawędziach.

#### Scenario: Próba zmiany rozmiaru

- **WHEN** użytkownik próbuje powiększyć okno lub przeciągnąć jego krawędź
- **THEN** okno zachowuje rozmiar 500 × 400

#### Scenario: Grafika na tle okna

- **WHEN** okno wyświetla grafikę w jasnym lub ciemnym motywie
- **THEN** jej środek pozostaje w pełni widoczny, a brzegi płynnie zanikają w tle bieżącego motywu
