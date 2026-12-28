# Pomoc OxiLog

## Synchronizacja logów

Log z laptopa w terenie można pobrać do głównego logu na innym komputerze w tej samej sieci. Oba komputery muszą mieć tę samą wersję OxiLog.

### Przed wyjazdem: Profile QSO na laptop

1. Na laptopie otwórz log i wybierz **Synchronizacja → Udostępnij log**.
2. Na głównym komputerze wybierz **Synchronizacja → Logi w sieci…** i zaznacz log laptopa.
3. Wybierz **Wyślij profile…**, zaznacz profile i naciśnij **Wyślij**. Na laptopie będą zablokowane.

### Po powrocie: QSO z laptopa

1. Udostępnij log na laptopie tak jak poprzednio.
2. Na głównym komputerze zaznacz go w oknie **Logi w sieci** i wybierz **Pobierz log**.
3. Raport podaje, ile QSO jest nowych, a ile pominięto i dlaczego. Pobranie można powtarzać: te same QSO nie dodadzą się drugi raz, a QSO już obecne w głównym logu się nie zmieniają.

Jeśli profil na laptopie zmienił się od ostatniego pobrania, program pokaże różnice i zapyta, czy utworzyć jego kopię.

### Gdy log nie pojawia się na liście

- Sprawdź, czy oba komputery są w tej samej sieci. Sieci dla gości często blokują połączenia między urządzeniami.
- Zezwól programowi na dostęp do sieci w zaporze Windows albo w ustawieniach macOS (Prywatność i ochrona → Sieć lokalna).
- Wpisz adres z okna na laptopie razem z portem, np. `192.168.1.20:51234`. Tak samo połączysz się przez VPN. Port zmienia się przy każdym włączeniu udostępniania.

Dopóki log jest udostępniony, każdy w tej sieci może go pobrać bez hasła. Udostępnianie wyłącza ponowne wybranie **Udostępnij log** albo zamknięcie logu.

## Aktualizacja programu

Wybierz **Pomoc → Sprawdź aktualizacje…**. Program sprawdza nową wersję tylko wtedy: nigdy sam, przy starcie ani w tle. Polecenie jest nieaktywne, gdy w Ustawieniach jest wyłączone **Łącz się z internetem**.

1. Jeśli jest nowsza wersja, okno pokazuje jej numer i opis zmian.
2. Dodaj do logu QSO wpisane w formularzu, bo niedodane przepadnie. Na Windows zamknij też inne uruchomione kopie OxiLog.
3. Naciśnij **Zaktualizuj i uruchom ponownie**. Program pobierze paczkę, sprawdzi jej podpis, zamknie się i uruchomi w nowej wersji. Logi i ustawienia zostają.

Pobieranie można anulować. Gdy aktualizacja się nie uda, okno podaje przyczynę, a szczegóły są w **Pomoc → Dziennik**.

### Gdy program nie może się sam zaktualizować

Okno pokazuje wtedy przycisk **Otwórz stronę wydania**, z której można pobrać nową wersję:

- **Windows:** sam aktualizuje się tylko program zainstalowany z pliku `setup.exe`. Wersję z archiwum `.zip` trzeba podmienić ręcznie.
- **macOS:** jeśli system uruchomił program z tymczasowego położenia, przenieś OxiLog do katalogu Aplikacje i uruchom go stamtąd.
- **Linux:** sam aktualizuje się program uruchomiony z pliku AppImage. Katalog z tym plikiem musi pozwalać na zapis.
