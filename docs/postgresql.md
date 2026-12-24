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

- Łączności i profile zapisane na innym komputerze pojawiają się po ponownym otwarciu logu.
- Gdy dwie osoby jednocześnie poprawiają to samo QSO, zostaje późniejszy zapis.
- **Zawody:** każde stanowisko proponuje następny numer na podstawie łączności, które widzi, więc dwa stanowiska mogą nadać ten sam numer.
- W czasie importu ADIF albo synchronizacji logów inne komputery mogą dostać komunikat, że baza jest zajęta. Nic nie jest wtedy zapisywane; wystarczy ponowić.

## Utrata połączenia

Log zostaje na ekranie, ale bez serwera nie da się nic zapisać. Wpisane dane zostają w oknie. Po powrocie sieci wystarczy zapisać jeszcze raz, bez ponownego otwierania logu.

Gdy połączenie zniknie w trakcie zapisu nowego QSO, program raz ponawia zapis i nie tworzy przy tym drugiego QSO. Jeśli i to się nie uda, komunikat ostrzega, że **QSO mogło zostać zapisane**. Sprawdź wtedy log, zanim zapiszesz je ponownie.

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
