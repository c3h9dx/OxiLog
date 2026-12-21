// Spike add-hamlib-direct 1.1: model Dummy (1), ustawienie i odczyt 14 025 000 Hz i CW.
// Budowanie: clang -I/opt/local/include -L/opt/local/lib -lhamlib main.c -o dummy
#include <hamlib/rig.h>
#include <stdio.h>

static int count_cb(const struct rig_caps *caps, rig_ptr_t data) {
    (void)caps;
    (*(int *)data)++;
    return 1;
}

int main(void) {
    rig_set_debug(RIG_DEBUG_NONE);
    printf("hamlib_version: %s\n", hamlib_version);
    printf("sizeof freq_t=%zu rmode_t=%zu pbwidth_t=%zu vfo_t=%zu rig_model_t=%zu token=%zu\n",
           sizeof(freq_t), sizeof(rmode_t), sizeof(pbwidth_t), sizeof(vfo_t),
           sizeof(rig_model_t), sizeof(hamlib_token_t));
    printf("RIG_VFO_CURR=0x%x HAMLIB_CACHE_ALL=%d RIG_PASSBAND_NOCHANGE=%ld "
           "RIG_CAPS_MFG_NAME_CPTR=%d RIG_CAPS_MODEL_NAME_CPTR=%d BUILTINFUNC=%d\n",
           RIG_VFO_CURR, HAMLIB_CACHE_ALL, (long)RIG_PASSBAND_NOCHANGE,
           RIG_CAPS_MFG_NAME_CPTR, RIG_CAPS_MODEL_NAME_CPTR, BUILTINFUNC);

    rig_load_all_backends();
    int n = 0;
    rig_list_foreach(count_cb, &n);
    printf("models: %d, model 1: %s %s\n", n, rig_get_caps_cptr(1, RIG_CAPS_MFG_NAME_CPTR),
           rig_get_caps_cptr(1, RIG_CAPS_MODEL_NAME_CPTR));

    RIG *rig = rig_init(RIG_MODEL_DUMMY);
    if (!rig) return 1;
    hamlib_token_t tok = rig_token_lookup(rig, "rig_pathname");
    printf("token rig_pathname=%ld set_conf=%d\n", (long)tok, rig_set_conf(rig, tok, "/dev/null"));
    int r = rig_open(rig);
    printf("rig_open=%d cache=%d\n", r, rig_set_cache_timeout_ms(rig, HAMLIB_CACHE_ALL, 0));
    printf("set_freq=%d\n", rig_set_freq(rig, RIG_VFO_CURR, 14025000.0));
    printf("set_mode=%d\n", rig_set_mode(rig, RIG_VFO_CURR, rig_parse_mode("CW"), RIG_PASSBAND_NOCHANGE));
    freq_t f = 0;
    rmode_t m = 0;
    pbwidth_t w = 0;
    int rf = rig_get_freq(rig, RIG_VFO_CURR, &f);
    int rm = rig_get_mode(rig, RIG_VFO_CURR, &m, &w);
    printf("get_freq=%d %.0f get_mode=%d %s width=%ld\n", rf, f, rm, rig_strrmode(m), (long)w);
    rig_close(rig);
    rig_cleanup(rig);
    return (f == 14025000.0 && m == RIG_MODE_CW) ? 0 : 2;
}
