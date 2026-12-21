/* Spike add-lotw-sync 1.2/1.3: tqsllib z zainstalowanego TQSL.
 *
 *   tqsl-spike list                      wersja, lokalizacje, certyfikaty
 *   tqsl-spike sign <lokalizacja> <adif> <out.tq8> [commit|rollback]
 *
 * Katalog danych TQSL: zmienna TQSLDIR (domyślnie ~/.tqsl). Hasło klucza: TQSL_PW.
 * Biblioteka ładowana przez dlopen ze ścieżki TQSLLIB.
 */
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef void *tQSL_Location;
typedef void *tQSL_Cert;
typedef void *tQSL_Converter;
typedef struct { int year, month, day; } tQSL_Date;

#define TQSL_SIGNINIT_ERROR 23
#define TQSL_PASSWORD_ERROR 24
#define TQSL_DUPLICATE_QSO 37

static void *lib;
static void *sym(const char *n) {
    void *p = dlsym(lib, n);
    if (!p) { fprintf(stderr, "brak symbolu %s\n", n); exit(2); }
    return p;
}
#define F(ret, name, args) static ret(*name) args
F(int, tqsl_init, (void));
F(const char *, tqsl_getErrorString, (void));
F(int, tqsl_getVersion, (int *, int *, int *));
F(int, tqsl_getConfigVersion, (int *, int *));
F(int, tqsl_initStationLocationCapture, (tQSL_Location *));
F(int, tqsl_endStationLocationCapture, (tQSL_Location *));
F(int, tqsl_getNumStationLocations, (tQSL_Location, int *));
F(int, tqsl_getStationLocationName, (tQSL_Location, int, char *, int));
F(int, tqsl_getStationLocationCallSign, (tQSL_Location, int, char *, int));
F(int, tqsl_getStationLocation, (tQSL_Location *, const char *));
F(int, tqsl_getStationLocationField, (tQSL_Location, const char *, char *, int));
F(int, tqsl_getLocationCallSign, (tQSL_Location, char *, int));
F(int, tqsl_getLocationDXCCEntity, (tQSL_Location, int *));
F(int, tqsl_selectCertificates, (tQSL_Cert **, int *, const char *, int, const tQSL_Date *, const void *, int));
F(int, tqsl_getCertificateCallSign, (tQSL_Cert, char *, int));
F(int, tqsl_getCertificateQSONotBeforeDate, (tQSL_Cert, tQSL_Date *));
F(int, tqsl_getCertificateQSONotAfterDate, (tQSL_Cert, tQSL_Date *));
F(int, tqsl_getCertificateNotAfterDate, (tQSL_Cert, tQSL_Date *));
F(int, tqsl_getCertificateKeyOnly, (tQSL_Cert, int *));
F(int, tqsl_beginADIFConverter, (tQSL_Converter *, const char *, tQSL_Cert *, int, tQSL_Location));
F(int, tqsl_setConverterAllowDuplicates, (tQSL_Converter, int));
F(int, tqsl_setConverterAppName, (tQSL_Converter, const char *));
F(const char *, tqsl_getConverterGABBI, (tQSL_Converter));
F(int, tqsl_getConverterCert, (tQSL_Converter, tQSL_Cert *));
F(int, tqsl_beginSigning, (tQSL_Cert, char *, int (*)(char *, int, void *), void *));
F(int, tqsl_converterCommit, (tQSL_Converter));
F(int, tqsl_converterRollBack, (tQSL_Converter));
F(int, tqsl_endConverter, (tQSL_Converter *));
static int *tQSL_Error;

static void load(void) {
    const char *path = getenv("TQSLLIB");
    lib = dlopen(path, RTLD_NOW | RTLD_LOCAL);
    if (!lib) { fprintf(stderr, "dlopen: %s\n", dlerror()); exit(2); }
#define L(n) *(void **)&n = sym(#n)
    L(tqsl_init); L(tqsl_getErrorString); L(tqsl_getVersion); L(tqsl_getConfigVersion);
    L(tqsl_initStationLocationCapture); L(tqsl_endStationLocationCapture);
    L(tqsl_getNumStationLocations); L(tqsl_getStationLocationName);
    L(tqsl_getStationLocationCallSign); L(tqsl_getStationLocation);
    L(tqsl_getStationLocationField); L(tqsl_getLocationCallSign); L(tqsl_getLocationDXCCEntity);
    L(tqsl_selectCertificates); L(tqsl_getCertificateCallSign);
    L(tqsl_getCertificateQSONotBeforeDate); L(tqsl_getCertificateQSONotAfterDate);
    L(tqsl_getCertificateNotAfterDate); L(tqsl_getCertificateKeyOnly);
    L(tqsl_beginADIFConverter); L(tqsl_setConverterAllowDuplicates); L(tqsl_setConverterAppName);
    L(tqsl_getConverterGABBI); L(tqsl_getConverterCert); L(tqsl_beginSigning);
    L(tqsl_converterCommit); L(tqsl_converterRollBack); L(tqsl_endConverter);
    tQSL_Error = sym("tQSL_Error");
}

static void die(const char *what) {
    int err = *tQSL_Error;
    fprintf(stderr, "%s: [%d] %s\n", what, err, tqsl_getErrorString());
    exit(1);
}

static int list(void) {
    int maj, min, upd, cmaj, cmin, n;
    tqsl_getVersion(&maj, &min, &upd);
    tqsl_getConfigVersion(&cmaj, &cmin);
    printf("tqsllib %d.%d.%d, config %d.%d\n", maj, min, upd, cmaj, cmin);
    tQSL_Location all;
    if (tqsl_initStationLocationCapture(&all)) die("initStationLocationCapture");
    if (tqsl_getNumStationLocations(all, &n)) die("getNumStationLocations");
    printf("lokalizacje: %d\n", n);
    for (int i = 0; i < n; i++) {
        char name[256], call[64], grid[64] = "", dxcc[64] = "";
        tqsl_getStationLocationName(all, i, name, sizeof name);
        tqsl_getStationLocationCallSign(all, i, call, sizeof call);
        tQSL_Location loc;
        if (tqsl_getStationLocation(&loc, name) == 0) {
            tqsl_getStationLocationField(loc, "GRIDSQUARE", grid, sizeof grid);
            tqsl_getStationLocationField(loc, "DXCC", dxcc, sizeof dxcc);
            tqsl_endStationLocationCapture(&loc);
        }
        printf("  \"%s\" call=%s grid=%s dxcc=%s\n", name, call, grid, dxcc);
    }
    tqsl_endStationLocationCapture(&all);
    tQSL_Cert *certs; int nc;
    if (tqsl_selectCertificates(&certs, &nc, NULL, 0, NULL, NULL, 0)) die("selectCertificates");
    printf("certyfikaty: %d\n", nc);
    for (int i = 0; i < nc; i++) {
        char call[64]; tQSL_Date b = {0}, a = {0}, exp = {0}; int keyonly = 0;
        tqsl_getCertificateCallSign(certs[i], call, sizeof call);
        tqsl_getCertificateQSONotBeforeDate(certs[i], &b);
        tqsl_getCertificateQSONotAfterDate(certs[i], &a);
        tqsl_getCertificateNotAfterDate(certs[i], &exp);
        tqsl_getCertificateKeyOnly(certs[i], &keyonly);
        printf("  %s QSO %04d-%02d-%02d..%04d-%02d-%02d, wygasa %04d-%02d-%02d%s\n", call,
               b.year, b.month, b.day, a.year, a.month, a.day, exp.year, exp.month, exp.day,
               keyonly ? " (sam klucz)" : "");
    }
    return 0;
}

static int pw_cb(char *buf, int size, void *user) {
    const char *pw = user ? user : "";
    snprintf(buf, size, "%s", pw);
    return 0;
}

static int sign(const char *locname, const char *adif, const char *out, const char *end) {
    tQSL_Location loc;
    char call[64]; int dxcc;
    if (tqsl_getStationLocation(&loc, locname)) die("getStationLocation");
    if (tqsl_getLocationCallSign(loc, call, sizeof call)) die("getLocationCallSign");
    if (tqsl_getLocationDXCCEntity(loc, &dxcc)) die("getLocationDXCCEntity");
    tQSL_Cert *certs; int nc;
    if (tqsl_selectCertificates(&certs, &nc, call, dxcc, NULL, NULL, 0)) die("selectCertificates");
    if (nc < 1) { fprintf(stderr, "brak certyfikatu dla %s\n", call); return 1; }
    tQSL_Converter conv;
    if (tqsl_beginADIFConverter(&conv, adif, certs, nc, loc)) die("beginADIFConverter");
    tqsl_setConverterAllowDuplicates(conv, 0);
    tqsl_setConverterAppName(conv, "OxiLog-spike");
    FILE *f = fopen(out, "w");
    int signed_n = 0, dupes = 0;
    for (;;) {
        const char *g = tqsl_getConverterGABBI(conv);
        if (g) { fputs(g, f); signed_n++; continue; }
        if (*tQSL_Error == TQSL_SIGNINIT_ERROR) {
            tQSL_Cert cert;
            if (tqsl_getConverterCert(conv, &cert)) die("getConverterCert");
            if (tqsl_beginSigning(cert, NULL, pw_cb, getenv("TQSL_PW"))) {
                int err = *tQSL_Error;
                fprintf(stderr, "beginSigning: [%d] %s\n", err, tqsl_getErrorString());
                tqsl_converterRollBack(conv);
                return 1;
            }
            continue;
        }
        if (*tQSL_Error == TQSL_DUPLICATE_QSO) { dupes++; continue; }
        break;
    }
    fclose(f);
    int err = *tQSL_Error; /* tqsl_getErrorString zeruje tQSL_Error */
    if (err) {
        fprintf(stderr, "konwersja: [%d] %s\n", err, tqsl_getErrorString());
    }
    /* GABBI zawiera też rekordy nagłówka (certyfikat, lokalizacja), więc signed_n to rekordy pliku. */
    printf("rekordy GABBI: %d, duplikaty: %d\n", signed_n, dupes);
    if (end && strcmp(end, "rollback") == 0) { tqsl_converterRollBack(conv); printf("rollback\n"); }
    else { tqsl_converterCommit(conv); printf("commit\n"); }
    tqsl_endConverter(&conv);
    return 0;
}

int main(int argc, char **argv) {
    load();
    if (tqsl_init()) die("tqsl_init");
    if (argc >= 2 && strcmp(argv[1], "list") == 0) return list();
    if (argc >= 5 && strcmp(argv[1], "sign") == 0) return sign(argv[2], argv[3], argv[4], argc > 5 ? argv[5] : NULL);
    fprintf(stderr, "użycie: list | sign <lokalizacja> <adif> <out.tq8> [commit|rollback]\n");
    return 2;
}
