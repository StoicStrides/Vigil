/* Traces the solid things in space: a derelict station, a lost probe and an astronaut. relief.py's companion.
   cc -O3 -march=native -ffast-math -fopenmp solid.c -o solid -lm ; ./solid THING PART X0 Y0 X1 Y1 SCALE out.raw
   Writes, for each of six light directions, linear rgb and alpha as floats. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct { float x, y, z; } V;
#define PI 3.14159265f
static inline V v(float x, float y, float z) { V r = {x, y, z}; return r; }
static inline V add(V a, V b) { return v(a.x + b.x, a.y + b.y, a.z + b.z); }
static inline V sub(V a, V b) { return v(a.x - b.x, a.y - b.y, a.z - b.z); }
static inline V mul(V a, float k) { return v(a.x * k, a.y * k, a.z * k); }
static inline float dot(V a, V b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static inline float len(V a) { return sqrtf(dot(a, a)); }
static inline V norm(V a) { return mul(a, 1 / (len(a) + 1e-9f)); }
static inline float mx(float a, float b) { return a > b ? a : b; }
static inline float mn(float a, float b) { return a < b ? a : b; }
static inline float cl(float a) { return a < 0 ? 0 : a > 1 ? 1 : a; }
static inline float ss(float a, float b, float x) { x = cl((x - a) / (b - a)); return x * x * (3 - 2 * x); }
static inline float fr(float x) { return x - floorf(x); }
static inline V rx(V p, float a) { float s = sinf(a), c = cosf(a); return v(p.x, p.y * c - p.z * s, p.y * s + p.z * c); }
static inline V ry(V p, float a) { float s = sinf(a), c = cosf(a); return v(p.x * c + p.z * s, p.y, -p.x * s + p.z * c); }
static inline V rz(V p, float a) { float s = sinf(a), c = cosf(a); return v(p.x * c - p.y * s, p.x * s + p.y * c, p.z); }
static float h1(int k) { unsigned n = (unsigned) k; n = (n << 13) ^ n; return ((n * (n * n * 15731u + 789221u) + 1376312589u) & 0x7fffffffu) / 2147483648.f; }
static float h3(int x, int y, int z) { return h1(x * 7919 + y * 104729 + z * 1299709 + 17); }
static float ns(V p) { int x = floorf(p.x), y = floorf(p.y), z = floorf(p.z); float a = p.x - x, b = p.y - y, c = p.z - z; a = a * a * (3 - 2 * a); b = b * b * (3 - 2 * b); c = c * c * (3 - 2 * c); float r = 0; for (int i = 0; i < 8; i++) r += h3(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2)) * ((i & 1) ? a : 1 - a) * ((i & 2) ? b : 1 - b) * ((i & 4) ? c : 1 - c); return r; }
static float fbm(V p, int o) { float s = 0, a = .5f; for (int i = 0; i < o; i++) { s += a * ns(p); p = add(mul(p, 2.03f), v(3.1f, 1.7f, 9.2f)); a *= .5f; } return s; }
static float box(V p, V b, float r) { V q = v(fabsf(p.x) - b.x + r, fabsf(p.y) - b.y + r, fabsf(p.z) - b.z + r); return len(v(mx(q.x, 0), mx(q.y, 0), mx(q.z, 0))) + mn(mx(q.x, mx(q.y, q.z)), 0) - r; }
static float cyl(V p, float r, float h, float k) { float a = sqrtf(p.x * p.x + p.z * p.z) - r + k, b = fabsf(p.y) - h + k; return mn(mx(a, b), 0) + sqrtf(mx(a, 0) * mx(a, 0) + mx(b, 0) * mx(b, 0)) - k; }
static float cap(V p, V a, V b, float r0, float r1) { V pa = sub(p, a), ba = sub(b, a); float h = cl(dot(pa, ba) / dot(ba, ba)); return len(sub(pa, mul(ba, h))) - (r0 + (r1 - r0) * h); }
static float smin(float a, float b, float k) { float h = cl(.5f + .5f * (b - a) / k); return b + (a - b) * h - k * h * (1 - h); }
static float ell(V p, V r) { float a = len(v(p.x / r.x, p.y / r.y, p.z / r.z)), b = len(v(p.x / r.x / r.x, p.y / r.y / r.y, p.z / r.z / r.z)); return a * (a - 1) / (b + 1e-6f); }

/* A material is a colour, how shiny it is, and light of its own. */
typedef struct { V c; float gloss, rough, metal; V glow; } M;
enum { HULL, DARK, GOLD, WHITE, PANEL, WINDOW, LAMP, SUIT, VISOR, GREY, RED };
typedef struct { float d; int m; } H;
static inline H un(H a, float d, int m) { if (d < a.d) { a.d = d; a.m = m; } return a; }
static int THING, PART;   /* PART 0 draws everything */
#define ON(n) (PART == 0 || PART == (n))

static H station(V p) {
  H h = {1e9f, HULL}; float R = 78, r = sqrtf(p.x * p.x + p.z * p.z), a = atan2f(p.z, p.x);
  if (PART == 2) { h = un(h, len(sub(p, v(0, 66, 0))) - 1.7f, LAMP); return h; }
  /* the ring, with a bite out of it */
  float torn = (fbm(v(a * 9, p.y * .35f, r * .35f), 3) - .45f) * .34f, gap = .47f + torn - fabsf(remainderf(a - .62f, 2 * PI));
  float k = remainderf(a, 2 * PI / 60) * R, seg = floorf(a / (2 * PI / 60) + .5f), big = remainderf(a, 2 * PI / 12) * R;
  float tube = box(v(r - R, p.y, 0), v(5.6f, 5.2f, 9), 1.4f); tube += .32f * ss(.55f, .1f, fabsf(fabsf(k) - 3.95f)) + .16f * ss(.3f, 0, fabsf(p.y - 1.4f)) + .16f * ss(.3f, 0, fabsf(p.y + 2.8f));
  float rib = box(v(r - R, p.y, big), v(6.7f, 6.3f, 1.5f), .5f), rail = mn(len(v(r - R - 5.9f, p.y - 5.2f, 0)) - .5f, len(v(r - R + 5.4f, p.y - 5.4f, 0)) - .55f);
  float pod = 1e9f; if (h1((int) seg + 400) > .72f) pod = box(v(r - R, p.y - 6.2f, k), v(3.4f, 1.3f, 2.6f), .4f); else if (h1((int) seg + 400) < .14f) pod = cyl(v(r - R - 1, p.y - 6.4f, k), 2, 1.6f, .4f);
  float ring = mn(mn(tube, rib), mn(rail, pod)) ; int m = HULL; if (pod < tube && pod < rib) m = GREY; if (rail < tube && rail < rib && rail < pod) m = DARK;
  if (tube <= rib && tube <= pod && r > R + 5.35f && fabsf(p.y + .7f) < .95f && fabsf(fr(a * R / 1.96f / 1.0f) - .5f) < .30f && h1((int) floorf(a * R / 1.96f) + 90) > .5f) m = WINDOW;
  float hollow = mx(ring, gap * R * .8f); if (hollow > ring + .01f && gap > -.012f) m = DARK;
  h = un(h, hollow * .8f, m);
  /* bent ribs left sticking out of the break */
  for (int i = 0; i < 9; i++) { float b = i < 5 ? .62f - .47f : .62f + .47f, s = i < 5 ? 1 : -1, y = -4 + 2.1f * (i % 5), l = .05f + .10f * h1(i + 60); V A = v(R * cosf(b), y, R * sinf(b)), B = v((R + 6 * (h1(i) - .5f)) * cosf(b + s * l), y + 5 * (h1(i + 9) - .4f), (R + 6 * (h1(i + 3) - .5f)) * sinf(b + s * l)); h = un(h, cap(p, A, B, .42f, .2f), DARK); }
  /* spokes, one of them snapped */
  for (int i = 0; i < 4; i++) { float b = i * PI / 2 + 1.35f, l = i == 3 ? 38 : R - 5; V q = ry(p, b); q = v(q.x, q.y, q.z); float d = box(v(q.x - l / 2 - 4, q.y, q.z), v(l / 2, 2.1f, 2.1f), .5f) + .3f * ss(.5f, 0, fabsf(remainderf(q.x, 7))); if (i == 3) d = mx(d, q.x - 38 + 6 * (fbm(mul(q, .6f), 2) - .4f)); h = un(h, d, HULL); h = un(h, mn(len(v(0, q.y - 2.7f, q.z - 1.6f)) + (q.x < 6 || q.x > l ? 50 : 0), len(v(0, q.y - 2.7f, q.z + 1.6f)) + (q.x < 6 || q.x > l ? 50 : 0)) - .35f, DARK); }
  /* the hub */
  float hub = cyl(p, 11, 15, 1.6f) + .4f * ss(.6f, 0, fabsf(remainderf(p.y, 7.5f))); float ang = remainderf(a, 2 * PI / 10) * 11; hub += .25f * ss(.45f, 0, fabsf(ang));
  h = un(h, hub, HULL); h = un(h, cyl(sub(p, v(0, 21, 0)), 7.2f, 7, 1) + .3f * ss(.4f, 0, fabsf(remainderf(p.y, 3))), GREY); h = un(h, cyl(sub(p, v(0, -21, 0)), 8, 7, 1.2f), HULL); h = un(h, cyl(sub(p, v(0, -30, 0)), 4.6f, 5, .8f), DARK); h = un(h, mx(len(sub(p, v(0, 27, 0))) - 6.4f, 27 - p.y), GREY);
  if (hub < .3f && fabsf(p.y - 3) < 1 && fabsf(ang) < 2 && h1((int) floorf(a * 1.6f) + 33) > .45f && h.m == HULL) h.m = WINDOW;
  h = un(h, cap(p, v(0, 32, 0), v(0, 65, 0), .8f, .35f), GREY); for (int i = 0; i < 3; i++) h = un(h, cap(p, v(-4 + i, 44 + 7 * i, 0), v(4 - i, 44 + 7 * i, 0), .3f, .3f), GREY);
  /* a pair of solar wings, one torn */
  for (int s = -1; s <= 1; s += 2) { V q = rx(sub(p, v(s * 27, -24, 0)), .5f); float d = box(q, v(17, .35f, 7), .1f); if (s > 0) d = mx(d, q.x - 6 + 8 * fbm(mul(q, .5f), 3) - 3); h = un(h, d, (fabsf(remainderf(q.x, 4.2f)) < .22f || fabsf(remainderf(q.z, 4.6f)) < .22f) ? GREY : PANEL); h = un(h, cap(p, v(s * 7, -24, 0), v(s * 44, -24, 0), .7f, .45f), GREY); }
  /* what came off, still drifting beside it */
  for (int i = 0; i < 14; i++) { float b = .62f + (h1(i + 200) - .5f) * .9f, q = R + 8 + 40 * h1(i + 210) * h1(i + 215); V c = v(q * cosf(b), 18 * (h1(i + 220) - .4f), q * sinf(b)); float s = .6f + 3 * powf(h1(i + 230), 3); V z = rz(rx(sub(p, c), 6 * h1(i + 240)), 6 * h1(i + 250)); h = un(h, box(z, v(s, s * .3f, s * (.5f + h1(i + 260))), .08f), i % 3 ? HULL : DARK); }
  return h;
}

static H probe(V p) {
  H h = {1e9f, WHITE};
  if (PART == 2) return un(h, len(sub(p, v(-108, -34, 10))) - 1.8f, LAMP);
  /* the dish */
  V q = sub(p, v(0, 14, 0)); float r = sqrtf(q.x * q.x + q.z * q.z), y = q.y - r * r / 118; float dish = mx(fabsf(y) - .55f, r - 44), a = atan2f(q.z, q.x); dish *= .72f; if (y < 0) dish += .5f * -ss(.6f, 0, fabsf(remainderf(a, 2 * PI / 12)) * r); h = un(h, dish - .1f * ss(.35f, .1f, fabsf(remainderf(r, 11))), WHITE); h = un(h, sqrtf((r - 44) * (r - 44) + (q.y - 16.4f) * (q.y - 16.4f)) - .95f, WHITE);
  for (int i = 0; i < 3; i++) { float b = i * 2 * PI / 3 + .5f; h = un(h, cap(q, v(27 * cosf(b), 6.2f, 27 * sinf(b)), v(3 * cosf(b), 41, 3 * sinf(b)), .55f, .45f), GREY); } h = un(h, cyl(sub(q, v(0, 42, 0)), 5.6f, 1.6f, .6f), WHITE); h = un(h, cyl(sub(q, v(0, 38.5f, 0)), 2.4f, 2.6f, .4f), DARK); h = un(h, cyl(sub(q, v(0, 5, 0)), 4, 5, .8f), GREY);
  /* ten-sided body, wrapped in foil */
  V b = sub(p, v(0, -4, 0)); float t = remainderf(atan2f(b.z, b.x), 2 * PI / 10), l = sqrtf(b.x * b.x + b.z * b.z), side = l * cosf(t) - 18.5f, bus = mx(side, fabsf(b.y) - 8); int face = floorf(atan2f(b.z, b.x) / (2 * PI / 10) + .5f); bus += .5f * ss(.8f, 0, fabsf(fabsf(l * sinf(t)) - 5.7f)); bus -= (face & 1) ? .9f * (fbm(mul(b, .75f), 3) - .4f) : .06f * ss(.3f, 0, fabsf(remainderf(b.y, 3.2f)));
  h = un(h, bus * .8f, (face & 1) ? GOLD : DARK); V g = sub(ry(p, 0), v(4, -4, 19.4f)); g = sub(p, v(18.5f * sinf(.314f), -4, 18.5f * cosf(.314f))); g = ry(g, -.314f); h = un(h, mx(sqrtf(g.x * g.x + g.y * g.y) - 5.2f, fabsf(g.z) - .5f) - .05f * ss(.2f, 0, fabsf(remainderf(sqrtf(g.x * g.x + g.y * g.y), .6f))), GOLD);
  h = un(h, cyl(sub(p, v(0, -15, 0)), 10, 3, 1), DARK); for (int i = 0; i < 4; i++) { float c = i * PI / 2 + .6f; h = un(h, cap(p, v(9 * cosf(c), -17, 9 * sinf(c)), v(12 * cosf(c), -21, 12 * sinf(c)), 1, 1.6f), GREY); }
  /* power units on their boom */
  V A = v(-17, -8, 4), D = v(-78, -24, 8), u = norm(sub(D, A)); h = un(h, cap(p, A, D, .8f, .7f), GREY);
  for (int i = 0; i < 3; i++) { V c = add(A, mul(u, 24 + i * 14.5f)), w = sub(p, c); float al = dot(w, u); V o = sub(w, mul(u, al)); float ro = len(o), an = atan2f(o.z, o.y); h = un(h, mx(ro - 4, fabsf(al) - 6), DARK); h = un(h, mx(mx(ro - 6.6f, fabsf(al) - 5.6f), fabsf(remainderf(an, 2 * PI / 6)) * ro - .35f), DARK); h = un(h, mx(ro - 4.4f, fabsf(fabsf(al) - 6) - .5f), GREY); }
  /* the long, thin mast */
  { V S = v(-12, -13, 8), E = v(-108, -34, 10); V d = norm(sub(E, S)); float L = len(sub(E, S)); V n1 = norm(v(-d.y, d.x, 0)), n2 = v(0, 0, 1); for (int i = 0; i < 3; i++) { float c = i * 2 * PI / 3; V o = add(mul(n1, 2 * cosf(c)), mul(n2, 2 * sinf(c))); (void) L; if (0) h = un(h, cap(p, add(S, o), add(E, mul(o, .3f)), .22f, .18f), GREY); } }
  /* instruments out on the other arm */
  V F = v(16, -8, 4), G = v(70, -28, 12); V d = norm(sub(G, F)); float L = len(sub(G, F)); V n1 = norm(v(-d.y, d.x, 0)); for (int s = -1; s <= 1; s += 2) h = un(h, cap(p, add(F, mul(n1, 2.6f * s)), add(G, mul(n1, 1.1f * s)), .5f, .4f), GREY); { V w = sub(p, F); float al = dot(w, d); if (al > 0 && al < L) { int i = al / 6; for (int j = i - 1; j <= i + 1; j++) if (j >= 0 && j < L / 6) { float s = j & 1 ? 1 : -1; h = un(h, cap(p, add(add(F, mul(d, j * 6)), mul(n1, 2.4f * s)), add(add(F, mul(d, j * 6 + 6)), mul(n1, -2.4f * s)), .28f, .28f), GREY); } } }
  V i1 = rz(sub(p, v(72, -29, 12)), .35f); h = un(h, box(i1, v(6, 5, 5), .6f) + .2f * ss(.3f, 0, fabsf(remainderf(i1.x, 3))), GOLD); h = un(h, cyl(rz(sub(p, v(78, -38, 14)), .2f), 3, 6, .5f), WHITE); h = un(h, cyl(rz(sub(p, v(78, -45, 14.5f)), .2f), 3.7f, 1.6f, .4f), DARK); h = un(h, cyl(rz(sub(p, v(68, -39, 15)), .5f), 2.2f, 5, .4f), WHITE); h = un(h, box(sub(p, v(52, -21, 11)), v(3.4f, 3, 3.4f), .4f), DARK);
  h = un(h, cap(p, v(0, -14, 4), v(-46, -92, 26), .42f, .24f), GREY); h = un(h, cap(p, v(4, -14, 4), v(54, -88, 20), .42f, .24f), GREY); h = un(h, cap(p, v(-60, -20, 8), v(-108, -34, 10), .45f, .3f), GREY);
  return h;
}

/* cloth that bunches where it bends */
static float cloth(V p, V a, V b, float r0, float r1, float at, float bunch, int seed) { V pa = sub(p, a), ba = sub(b, a); float L = len(ba), h = cl(dot(pa, ba) / (L * L)); float d = len(sub(pa, mul(ba, h))) - (r0 + (r1 - r0) * h); if (d > 3) return d * .9f; float near = expf(-powf((h - at) * L / 6.5f, 2)), w = sinf(h * L * 1.55f + 2.2f * ns(add(mul(p, .22f), v(seed, 0, 0))) * 3) ; return d + bunch * near * w * .55f - .5f * (fbm(add(mul(p, .42f), v(seed * 3, 0, 0)), 3) - .45f) - .05f * ss(.4f, 0, fabsf(remainderf(h * L, 9))); }
static H astronaut(V p) {
  H h = {1e9f, SUIT}; const V sh1 = v(17, 17, 3), sh2 = v(-17, 17, -2), hp1 = v(8, -17, 1), hp2 = v(-8, -17, 0);
  if (ON(1)) { /* the torn tether */ V q = v(-12, 2, -14); float d = 1e9f; for (int i = 1; i < 30; i++) { float t = i / 29.f; V n = v(-12 - 104 * t + 11 * sinf(t * 7), 2 - 15 * sinf(t * 8) * t - 28 * t, -14 + 6 * sinf(t * 9)); d = mn(d, cap(p, q, n, 1.15f, 1.15f)); q = n; } h = un(h, d + .14f * sinf((p.x + p.y) * 3.2f), GREY); }
  if (ON(2)) { V kn = v(-14, -42, 9), an = v(-25, -62, -6); float d = smin(cloth(p, hp2, kn, 9.4f, 7.8f, .92f, .9f, 3), cloth(p, kn, an, 7.8f, 6.4f, .08f, .9f, 4), 2.4f); h = un(h, d * .8f, SUIT); h = un(h, mx(cap(p, an, v(-26.6f, -65, -8), 7.1f, 7.1f), -1e9f), GREY); V b = rx(rz(sub(p, v(-29, -70, -6)), -.5f), .3f); h = un(h, smin(ell(b, v(6.8f, 6.4f, 7)), ell(sub(b, v(0, -1.6f, 6)), v(6, 4.4f, 9)), 3), WHITE); h = un(h, box(sub(b, v(0, -5.6f, 4)), v(6, 1.3f, 11), 1), DARK); }
  if (ON(3)) { V el = v(-32, 4, 8), wr = v(-41, -14, 16); float d = smin(cloth(p, sh2, el, 7.6f, 6.3f, .9f, .8f, 7), cloth(p, el, wr, 6.3f, 5, .1f, .8f, 8), 2); h = un(h, d * .8f, SUIT); h = un(h, cap(p, wr, v(-42, -17, 17.4f), 5.7f, 5.7f), RED); V c = v(-43.6f, -21.5f, 19); d = ell(sub(p, c), v(4.6f, 5.2f, 3.8f)); for (int i = 0; i < 4; i++) d = smin(d, cap(p, add(c, v(-3 + i * 2, -3, 1)), add(c, v(-3.4f + i * 2.2f, -8.6f + fabsf(i - 1.5f), 5)), 1.45f, 1.15f), .7f); d = smin(d, cap(p, add(c, v(3, 1, 1)), add(c, v(6.4f, -3.6f, 4.4f)), 1.6f, 1.25f), .8f); h = un(h, d, WHITE); }
  if (ON(4)) {
    float d = smin(ell(sub(p, v(0, 8, 0)), v(17, 19, 12.5f)), box(sub(p, v(0, -11, 0)), v(14, 9, 10), 7), 6); d -= .6f * (fbm(mul(p, .35f), 3) - .45f); d += .35f * sinf(p.y * 1.7f + 3 * ns(mul(p, .2f))) * expf(-powf((p.y + 6) / 5, 2)); h = un(h, d * .8f, SUIT);
    h = un(h, box(sub(p, v(0, 8, -16)), v(16, 22, 9), 3.4f) + .2f * ss(.4f, 0, fabsf(remainderf(p.y, 11))) + .2f * ss(.4f, 0, fabsf(fabsf(p.x) - 9)), WHITE); h = un(h, box(sub(p, v(0, -16, -16)), v(12, 3, 7), 1.4f), GREY);
    V c = sub(p, v(0, 6, 13.5f)); h = un(h, box(c, v(9, 5.4f, 3.4f), 1), GREY); for (int i = 0; i < 4; i++) h = un(h, cyl(rx(sub(c, v(-6 + i * 4, 2.2f, 3.6f)), PI / 2), 1.1f, .8f, .2f), i == 1 ? RED : DARK); h = un(h, box(sub(c, v(1, -1.8f, 3.5f)), v(5.6f, 1.6f, .3f), .1f), DARK); h = un(h, box(sub(c, v(-7, -1.8f, 3.6f)), v(.9f, .9f, .3f), .1f), LAMP);
    for (int s = -1; s <= 1; s += 2) { V a = v(s * 6, 1, 15), b = v(s * 15, -4, 13), e = v(s * 17, 6, -8); h = un(h, mn(cap(p, a, b, 1.25f, 1.25f), cap(p, b, e, 1.25f, 1.25f)) + .12f * sinf(p.y * 4 + p.z * 4), s > 0 ? RED : GREY); }
    h = un(h, cyl(sub(p, v(0, 26, 0)), 12, 2.2f, .8f), GREY); V e = sub(p, v(0, 38, 1)); float hel = len(v(e.x, e.y * .97f, e.z)) - 15; V w = sub(e, v(0, -.4f, 5.4f)); float vis = ell(w, v(12.2f, 10.8f, 11.4f)); h = un(h, mx(hel, -(vis - .7f)) , WHITE); h = un(h, vis, VISOR); h = un(h, fabsf(mx(vis - .9f, -hel - 1.4f)) - .35f > .4f ? 1e9f : 1e9f, GREY);
    for (int s = -1; s <= 1; s += 2) { h = un(h, box(sub(e, v(s * 14.4f, 3, 3)), v(1.7f, 3.2f, 4), .6f), GREY); h = un(h, len(sub(e, v(s * 14.6f, 3, 7.2f))) - 1.3f, LAMP); }
  }
  if (ON(5)) { V kn = v(15, -43, 14), an = v(9, -64, 0); float d = smin(cloth(p, hp1, kn, 9.8f, 8, .92f, .9f, 1), cloth(p, kn, an, 8, 6.6f, .08f, .9f, 2), 2.4f); h = un(h, d * .8f, SUIT); h = un(h, cap(p, an, v(8.6f, -67, -1), 7.3f, 7.3f), GREY); V b = rx(sub(p, v(8, -73, 1)), .4f); h = un(h, smin(ell(b, v(7, 6.4f, 7)), ell(sub(b, v(0, -1.6f, 6)), v(6.2f, 4.4f, 9)), 3), WHITE); h = un(h, box(sub(b, v(0, -5.6f, 4)), v(6.2f, 1.3f, 11), 1), DARK); }
  if (ON(6)) { V el = v(33, 7, 14), wr = v(43, -8, 25); float d = smin(cloth(p, sh1, el, 7.8f, 6.5f, .9f, .8f, 5), cloth(p, el, wr, 6.5f, 5.2f, .1f, .8f, 6), 2); h = un(h, d * .8f, SUIT); h = un(h, cap(p, wr, v(44, -10.6f, 26.6f), 5.8f, 5.8f), RED); V c = v(46, -14.6f, 29); d = ell(sub(p, c), v(4.8f, 5.2f, 4)); for (int i = 0; i < 4; i++) d = smin(d, cap(p, add(c, v(-2.6f + i * 2, -3, 1)), add(c, v(-1.6f + i * 2.3f, -9 + fabsf(i - 1.5f), 4)), 1.5f, 1.2f), .7f); d = smin(d, cap(p, add(c, v(-3.4f, 1, 1)), add(c, v(-6.8f, -3, 4)), 1.6f, 1.3f), .8f); h = un(h, d, WHITE); h = un(h, box(rz(sub(p, v(27, 13, 14)), -.6f), v(3.4f, 2.4f, 5), .4f), RED); }
  return h;
}

static V turn(V p) { /* from the picture into the thing's own space */
  if (THING == 0) return ry(rx(rz(p, .27f), -.37f), .25f);
  if (THING == 1) return ry(rx(rz(p, .16f), -.42f), -.35f);
  return ry(rx(rz(p, .36f), -.12f), .42f);
}
static H map(V p) { return THING == 0 ? station(p) : THING == 1 ? probe(p) : astronaut(p); }
static float D(V p) { return map(turn(p)).d; }
static M mat(int m, V p) {
  M r = {v(.5f, .52f, .55f), .5f, .45f, 0, v(0, 0, 0)}; float n = fbm(mul(p, .22f), 4), f = fbm(mul(p, 1.6f), 3), st = fbm(v(p.x * .9f, p.y * .12f, p.z * .9f), 3);
  switch (m) {
    case HULL: r.c = mul(v(.40f, .50f, .60f), .45f + .9f * n); if (st > .56f) r.c = mul(r.c, 1 - (st - .56f) * 3.4f); if (f > .64f) r.c = add(r.c, v(.10f, .05f, .02f)); r.gloss = .7f; r.rough = .42f; break;
    case GREY: r.c = mul(v(.52f, .57f, .63f), .55f + .7f * n); r.gloss = .8f; r.rough = .35f; r.metal = .3f; break;
    case DARK: r.c = mul(v(.09f, .10f, .12f), .6f + n); r.gloss = .5f; break;
    case GOLD: r.c = mul(v(.95f, .60f, .20f), .5f + .8f * n); r.gloss = 1.6f; r.rough = .24f; r.metal = 1; break;
    case WHITE: r.c = mul(v(.80f, .84f, .90f), .72f + .45f * n); if (f > .66f) r.c = mul(r.c, .78f); r.gloss = .7f; r.rough = .36f; break;
    case PANEL: r.c = mul(v(.05f, .09f, .24f), .6f + n); r.gloss = 1.8f; r.rough = .16f; break;
    case WINDOW: r.c = v(.3f, .2f, .1f); r.glow = mul(v(1, .66f, .28f), .55f + 1.1f * h1((int) floorf(p.x * .7f) * 31 + (int) floorf(p.z * .7f))); break;
    case LAMP: r.glow = THING == 2 ? v(.5f, 1.3f, 1.5f) : v(.95f, .085f, .04f); break;
    case SUIT: r.c = mul(v(.74f, .78f, .84f), .66f + .5f * n); { float w = fabsf(fr(p.y * 3.2f) - .5f) + fabsf(fr(p.x * 3.2f) - .5f); r.c = mul(r.c, .94f + .08f * w); } r.gloss = .18f; r.rough = .7f; break;
    case VISOR: r.c = v(1, .66f, .24f); r.gloss = 2.4f; r.rough = .07f; r.metal = 1; break;
    case RED: r.c = mul(v(.70f, .16f, .10f), .6f + .7f * n); r.gloss = .4f; break;
  }
  return r;
}

int main(int c, char **a) {
  THING = !strcmp(a[1], "station") ? 0 : !strcmp(a[1], "probe") ? 1 : 2; PART = atoi(a[2]); float x0 = atof(a[3]), y0 = atof(a[4]), x1 = atof(a[5]), y1 = atof(a[6]), K = atof(a[7]);
  int W = (x1 - x0) * K, Hh = (y1 - y0) * K, N = 6; float *o = calloc((size_t) W * Hh * 4 * N, 4); if (!o) return 1;
  #pragma omp parallel for schedule(dynamic, 4)
  for (int j = 0; j < Hh; j++) for (int i = 0; i < W; i++) {
    float px = x0 + (i + .5f) / K, py = -(y0 + (j + .5f) / K), z = 130, d = 0; H h = {0, 0}; int hit = 0; float near = 1e9f, nz = 0;
    for (int s = 0; s < 170 && z > -130; s++) { h = map(turn(v(px, py, z))); d = h.d; if (d < near) { near = d; nz = z; } if (d < .022f) { hit = 1; break; } z -= d * .86f; }
    float cover = 1; if (!hit) { cover = cl(.5f - near * K * .8f); if (cover <= .01f) continue; z = nz; h = map(turn(v(px, py, z))); }
    V p = v(px, py, z); float e = .05f; V n = norm(v(D(add(p, v(e, 0, 0))) - D(sub(p, v(e, 0, 0))), D(add(p, v(0, e, 0))) - D(sub(p, v(0, e, 0))), D(add(p, v(0, 0, e))) - D(sub(p, v(0, 0, e))))); if (n.z < 0) n.z = 0, n = norm(n);
    M m = mat(h.m, turn(p)); float ao = 0, w = 1; for (int k = 1; k < 6; k++) { float q = k * 1.05f; ao += w * mx(0, q - D(add(p, mul(n, q)))); w *= .62f; } ao = cl(1 - ao * .42f);
    for (int l = 0; l < N; l++) {
      float g = l * PI / 3; V L = norm(v(cosf(g), sinf(g), .42f)); float nl = dot(n, L), sh = 1; if (nl > 0) for (float t = .5f; t < 90;) { float q = D(add(p, mul(L, t))); if (q < .03f) { sh = 0; break; } sh = mn(sh, 11 * q / t); t += mx(q, .3f); } sh = cl(sh);
      V hv = norm(add(L, v(0, 0, 1))); float nh = mx(0, dot(n, hv)), pw = 2 / (m.rough * m.rough * m.rough * m.rough + 1e-4f), sp = powf(nh, mn(pw, 1400)) * (pw + 8) * .012f; sp = mn(sp, 7) * m.gloss; float ed = powf(1 - n.z, 4);
      V light = v(.92f, .97f, 1.06f), out; float di = mx(0, nl) * sh; V spc = m.metal > .5f ? m.c : v(1, 1, 1);
      out = mul(m.c, (di * 1.5f * (1 - .65f * m.metal) + .018f * ao)); out = add(out, mul(spc, sp * di * .9f)); out = add(out, mul(add(mul(m.c, .7f), v(.1f, .12f, .15f)), ed * (.13f + .85f * mx(0, n.x * L.x + n.y * L.y) * sh) * ao));
      if (h.m == VISOR) { V r = sub(mul(n, 2 * n.z), v(0, 0, 1)); float hz = r.y + .16f * r.x * r.x; float sky = ss(-.02f, .05f, hz), sun = powf(mx(0, dot(r, L)), 90) * 5, glow = powf(mx(0, dot(r, L)), 5) * .5f, star = h3((int) floorf(r.x * 70), (int) floorf(r.y * 70), 4) > .985f ? .5f * sky : 0; float band = expf(-powf(hz / .035f, 2)); V env = add(add(mul(v(.30f, .55f, 1), band * .85f), mul(v(.05f, .08f, .16f), (1 - sky) * (.6f + fbm(mul(r, 6), 3)))), add(mul(v(1, .92f, .8f), sun + glow), v(star, star, star))); out = add(v(env.x * (m.c.x * .75f + .25f), env.y * (m.c.y * .75f + .25f), env.z * (m.c.z * .75f + .25f)), mul(m.c, .035f + ed * .5f)); }
      out = v(out.x * light.x, out.y * light.y, out.z * light.z); out = add(out, m.glow); float *q = o + ((size_t) l * Hh * W + (size_t) j * W + i) * 4; q[0] = out.x * cover; q[1] = out.y * cover; q[2] = out.z * cover; q[3] = cover;
    }
  }
  FILE *f = fopen(a[8], "wb"); fwrite(o, 16, (size_t) W * Hh * N, f); fclose(f); fprintf(stderr, "%s %d: %dx%d\n", a[1], PART, W, Hh); return 0;
}
