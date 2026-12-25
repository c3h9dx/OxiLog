# Log na serwerze PostgreSQL

Log może być w pliku SQLite albo w bazie PostgreSQL na serwerze. Wybierasz to przy tworzeniu logu i nie da się tego później zmienić. Log na serwerze może mieć otwarty kilka komputerów jednocześnie.

Jeden log to jedna osobna baza. Program tworzy w niej tabele sam, ale bazę i konto zakłada administrator serwera. Potrzebny jest PostgreSQL 14 albo nowszy.

## Założenie bazy i konta

Na serwerze, jako administrator bazy (np. `sudo -u postgres psql`):

```sql
CREATE ROLE oxilog LOGIN PASSWORD 'tu-wpisz-haslo';
CREATE DATABASE sp9abc_dom OWNER oxilog ENCODING 'UTF8' TEMPLATE template0;
REVOKE CONNECT ON DATABASE sp9abc_dom FROM PUBLIC;
```

Każdy następny log to następne polecenie `CREATE DATABASE`. Kilku operatorów może używać tego samego konta.

Serwer musi przyjmować połączenia z sieci. W `postgresql.conf` ustaw `listen_addresses`, a w `pg_hba.conf` dopisz swoją sieć i przeładuj ustawienia:

```
hostssl  sp9abc_dom  oxilog  192.168.1.0/24  scram-sha-256
```

`hostssl` przyjmuje tylko połączenia szyfrowane. Nie wystawiaj serwera bezpośrednio do internetu; z zewnątrz łącz się przez VPN.

### Konto tylko do odczytu

Takie konto otworzy log, a przy próbie zapisu program pokaże brak uprawnień. Polecenia wykonaj w bazie logu, gdy log już istnieje:

```sql
CREATE ROLE oxilog_odczyt LOGIN PASSWORD 'inne-haslo';
GRANT CONNECT ON DATABASE sp9abc_dom TO oxilog_odczyt;
GRANT USAGE ON SCHEMA public TO oxilog_odczyt;
GRANT SELECT ON ALL TABLES IN SCHEMA public TO oxilog_odczyt;
```

## Otwieranie w programie

- **Nowy log:** na ekranie startowym wybierz PostgreSQL i **Utwórz log…**. Baza musi być pusta. Bazy z innymi tabelami program nie przyjmie.
- **Istniejący log:** **Log → Otwórz log z PostgreSQL…** albo ten sam przycisk na ekranie startowym.
- **Sprawdź połączenie** mówi, czy baza jest pusta, zawiera log, czy należy do innego programu. Niczego nie zmienia.

Program pamięta ostatnie udane połączenie i otwiera ten log przy następnym starcie. Hasło jest w pliku ustawień zaszyfrowane.

## Szyfrowanie

| Tryb | Kiedy |
|---|---|
| Szyfrowane, sprawdzony certyfikat serwera (domyślny) | Serwer ma certyfikat, któremu ufa Twój system, a w polu Serwer jest nazwa z tego certyfikatu |
| Szyfrowane, bez sprawdzenia certyfikatu | Serwer ma własny certyfikat, np. ten z instalacji w Debianie i Ubuntu. Połączenia nie da się podsłuchać, ale program nie sprawdza, czy to właściwy serwer |
| Nieszyfrowane | Tylko w zaufanej sieci: hasło i log można podsłuchać |

Program nigdy sam nie przechodzi do słabszego trybu. Gdy szyfrowanie się nie uda, błąd to nazywa.

## Praca kilku komputerów

- Łączności, Profile QSO i operatorzy zapisani na innym komputerze albo przez inny program pojawiają się same, zwykle w ciągu sekundy. Wpis w New QSO, otwarta edycja, zaznaczenie i miejsce na liście się nie zmieniają.
- Import ADIF pojawia się na innych komputerach w całości, gdy się skończy.
- Gdy ktoś usunie Profil QSO, który masz aktywny, program pokaże jego nazwę i trzeba wybrać inny.
- Gdy dwie osoby jednocześnie poprawiają to samo QSO, zostaje późniejszy zapis.
- **Zawody:** każde stanowisko proponuje następny numer na podstawie łączności, które widzi, więc dwa stanowiska mogą nadać ten sam numer, zwłaszcza offline.
- W czasie importu ADIF albo synchronizacji logów inne komputery mogą dostać komunikat, że baza jest zajęta. Nic nie jest wtedy zapisywane; wystarczy ponowić.

Program musi łączyć się z serwerem bezpośrednio. Przez pośrednika w trybie transakcji, np. PgBouncer, zmiany z innych komputerów nie docierają.

## Praca bez połączenia

Gdy sieć albo serwer przestanie działać, program sam przechodzi w tryb offline, najpóźniej po 15 sekundach. Log zostaje otwarty, a pasek stanu pokazuje **Offline** i liczbę QSO czekających na wysłanie.

- **Nowe QSO**, także z WSJT-X, zapisują się na dysku tego komputera z właściwym czasem.
- **Log, duplikaty, zawody, DXCC, dyplomy, mapa i eksport do plików** działają na lokalnej kopii razem z czekającymi QSO.
- **Niedostępne** są: edycja i usuwanie QSO z serwera, zmiany Profili QSO, nowe zawody, importy, przeliczanie DXCC, oznaczanie kart jako wysłanych, serwisy internetowe i synchronizacja logów. Aktywny profil i operatora można wybierać.

Program sprawdza połączenie co 10 sekund. Po jego powrocie sam wysyła czekające QSO i wczytuje log. Kliknięcie **Offline** na pasku stanu łączy od razu.

Pierwsza kolumna okna Log oznacza QSO, których nie ma jeszcze na serwerze:

| Znak | Znaczenie | Zmiana i usunięcie |
|---|---|---|
| ⏳ | Czeka na wysłanie | Tak |
| ❓ | Połączenie zniknęło w trakcie zapisu, więc QSO mogło już dotrzeć na serwer. Nie powstanie drugi raz | Po powrocie połączenia |
| ⚠ | Serwer odrzucił QSO; przyczyna jest w jego edycji | Tak |

Odrzucone QSO program wysyła ponownie po poprawieniu, po kliknięciu ich liczby na pasku stanu i przy następnym otwarciu logu. Gdy Profil QSO czekającej łączności usunięto w tym czasie na serwerze, program go odtwarza i o tym informuje.

Program uruchomiony bez sieci otwiera ostatni log z lokalnej kopii. Na komputerze, na którym log nie był jeszcze otwierany, kopii nie ma, więc zobaczysz błąd połączenia.

### Gdzie jest lokalna kopia

W katalogu danych programu, w podkatalogu `offline`, jeden plik `.oxicache` na log:

| System | Katalog |
|---|---|
| macOS | `~/Library/Application Support/oxilog/offline` |
| Linux | `~/.local/share/oxilog/offline` |
| Windows | `%APPDATA%\oxilog\offline` |

**Nie usuwaj tego pliku, gdy pasek stanu pokazuje czekające albo odrzucone QSO: nie ma ich nigdzie indziej.** Plik nie jest zaszyfrowany i nie da się go otworzyć jako zwykłego logu.

## Kopia zapasowa

```bash
pg_dump -h 192.168.1.20 -U oxilog -Fc sp9abc_dom > sp9abc_dom.dump
```

Odtworzenie do nowej, pustej bazy założonej tak jak wyżej:

```bash
pg_restore -h 192.168.1.20 -U oxilog --no-owner -d sp9abc_dom_kopia sp9abc_dom.dump
```

Do przeniesienia samych łączności wystarczy **Log → Eksport ADIF**.

Tabele i kolumny opisuje [schema.md](schema.md).
