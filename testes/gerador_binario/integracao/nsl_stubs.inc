/* Stubs de ligacao para o proprio compilador Stage2.
   O compilador nao executa os backends de layout/shape/render da NSL.
   Programas finais que usam NSL devem ligar a implementacao real. */
int64_t nebula_nsl_taffy_compute(NebulaLista a, double b, double c, NebulaLista d) {
    (void)a; (void)b; (void)c; (void)d; return -1;
}
int64_t nebula_nsl_harfbuzz_shape(NebulaLista a, const char *b, const char *c, double d) {
    (void)a; (void)b; (void)c; (void)d; return -1;
}
int64_t nebula_nsl_skia_render_rect(NebulaLista a, uint64_t b, uint64_t c, uint64_t d, double e, double f, double g, double h) {
    (void)a; (void)b; (void)c; (void)d; (void)e; (void)f; (void)g; (void)h; return -1;
}
int64_t nebula_nsl_skia_gpu_render_rect(NebulaLista a, uint64_t b, uint64_t c, uint64_t d, double e, double f, double g, double h) {
    (void)a; (void)b; (void)c; (void)d; (void)e; (void)f; (void)g; (void)h; return -1;
}
int64_t nebula_nsl_skia_render_glyphs(NebulaLista a, NebulaLista b, uint64_t c, uint64_t d, uint64_t e, const char *f, double g, double h, double i) {
    (void)a; (void)b; (void)c; (void)d; (void)e; (void)f; (void)g; (void)h; (void)i; return -1;
}
int64_t nebula_nsl_skia_gpu_render_glyphs(NebulaLista a, NebulaLista b, uint64_t c, uint64_t d, uint64_t e, const char *f, double g, double h, double i) {
    (void)a; (void)b; (void)c; (void)d; (void)e; (void)f; (void)g; (void)h; (void)i; return -1;
}
