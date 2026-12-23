# Spec Delta

## ADDED Requirements

### Requirement: Wybór własnego znaku w Dyplomach
Okno Dyplomy SHALL mieć nad listą dyplomów listę rozwijaną „Mój znak” z pozycją „wszystkie” i alfabetycznie ułożonymi własnymi znakami, które występują w QSO otwartego logu. Domyślnie MUST być wybrana pozycja „wszystkie”. Znaki różniące się dodatkiem, np. SP8ABC i SP8ABC/P, MUST być osobnymi pozycjami.

#### Scenario: Znaki z logu
- **GIVEN** log z QSO pod znakami SP8ABC i SP8ABC/P oraz z profilem ze znakiem SP8XYZ bez QSO
- **WHEN** operator otwiera okno Dyplomy i rozwija listę „Mój znak”
- **THEN** lista ma kolejno pozycje „wszystkie”, SP8ABC i SP8ABC/P

### Requirement: Dyplomy liczone dla własnego znaku
Po wyborze znaku wszystkie dyplomy SHALL liczyć się tylko z QSO zrobionych pod tym znakiem: liczniki na liście dyplomów, tabele, nagłówki, podsumowania i lokatory VUCC. Potwierdzenia QSO pod innymi znakami MUST NOT się liczyć. Wybór „wszystkie” MUST obejmować wszystkie QSO logu, także bez znaku stacji. Wybór MUST NOT zmieniać okna DXCC, oznaczeń spotów ani okna Log.

#### Scenario: Wybór znaku
- **GIVEN** log z QSO z Monako na 20M pod SP8ABC i z Japonią na 20M pod SP8XYZ
- **WHEN** operator wybiera SP8ABC
- **THEN** w DXCC zrobione jest Monako, a Japonia nie, i licznik DXCC na liście dyplomów wynosi 1

#### Scenario: Potwierdzenie pod innym znakiem
- **GIVEN** niepotwierdzone QSO z Monako pod SP8ABC i potwierdzone w LoTW QSO z Monako pod SP8XYZ
- **WHEN** operator wybiera SP8ABC
- **THEN** Monako jest zrobione, ale niepotwierdzone

#### Scenario: Zmiana dyplomu
- **GIVEN** wybrany znak SP8ABC w szczegółach DXCC
- **WHEN** operator przechodzi do SOTA, a potem do VUCC
- **THEN** oba dyplomy obejmują tylko QSO pod SP8ABC, a wybór znaku się nie zmienia

#### Scenario: Pozostałe okna
- **GIVEN** Japonia zrobiona tylko pod SP8XYZ
- **WHEN** operator wybiera w Dyplomach SP8ABC
- **THEN** okno DXCC i oznaczenia spotów nadal pokazują Japonię jako zrobioną

### Requirement: Własny znak QSO w dyplomach
Własnym znakiem QSO SHALL być znak stacji z Profilu QSO, a w QSO bez profilu znak stacji zapisany w QSO. Gdy QSO z profilem ma nadpisany znak stacji, MUST liczyć się znak nadpisany.

#### Scenario: QSO z profilem
- **GIVEN** QSO w profilu „Dom” ze znakiem SP8ABC, bez nadpisań
- **WHEN** operator wybiera SP8ABC
- **THEN** QSO liczy się w dyplomach

#### Scenario: QSO bez profilu
- **GIVEN** QSO bez profilu ze znakiem stacji SP8ABC
- **WHEN** operator wybiera SP8ABC
- **THEN** QSO liczy się w dyplomach

#### Scenario: Nadpisany znak
- **GIVEN** QSO z importu w profilu ze znakiem SP8ABC, z nadpisanym znakiem stacji SP8XYZ
- **WHEN** operator wybiera SP8ABC, a potem SP8XYZ
- **THEN** QSO liczy się tylko przy SP8XYZ

### Requirement: Aktualność wyboru własnego znaku
Lista znaków i wyniki dla wybranego znaku SHALL odświeżać się po zmianie QSO i Profili QSO bez ponownego otwierania okna. Gdy w logu nie ma już QSO pod wybranym znakiem, wybór MUST wrócić do „wszystkie”. Wybór MUST zostać po zamknięciu i otwarciu okna Dyplomy, a po otwarciu innego logu wrócić do „wszystkie”.

#### Scenario: Nowe QSO
- **GIVEN** wybrany znak SP8ABC
- **WHEN** operator zapisuje QSO z nowym krajem w profilu ze znakiem SP8XYZ
- **THEN** wyniki dla SP8ABC się nie zmieniają, a lista znaków zawiera SP8XYZ

#### Scenario: Zmiana znaku w profilu
- **GIVEN** wybrany znak SP8ABC, który ma tylko profil „Dom” z 30 QSO bez nadpisań
- **WHEN** operator zmienia znak profilu „Dom” na SP8XYZ
- **THEN** wybór wraca do „wszystkie”, a lista zawiera SP8XYZ zamiast SP8ABC

#### Scenario: Inny log
- **GIVEN** wybrany znak SP8ABC
- **WHEN** operator otwiera inny log, w którym też są QSO pod SP8ABC
- **THEN** wybrana jest pozycja „wszystkie”
