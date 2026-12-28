// Paints a wood from real distances: every trunk, twig and blade of grass is a rod at a place in metres.
// Five pictures come out: what's always faintly there, light from something to the left, the same from the right, mist, and cover.
// This is ../../tools/art/wood.c for a taller screen: it also takes where the picture starts.
// wood in.bin out.f32 W H px zNear zFar ground behind left top
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
typedef struct { float ax, ay, az, ar, bx, by, bz, br, s, seed, kind, tone; } Rod;
typedef struct { float x, z, r, pad; } Post;
static const float F = 520, HY = 222, EYE = 1.15f, CX = 440;
static const float LX = .02f, LY = 1.98f, LZ = 5.6f;            // where the time hangs
static inline uint32_t hh(int x, int y, int z) { uint32_t h = (uint32_t)x * 374761393u + (uint32_t)y * 668265263u + (uint32_t)z * 2147483647u; h = (h ^ (h >> 13)) * 1274126177u; return h ^ (h >> 16); }
static inline float v3(float x, float y, int z) { int i = floorf(x), j = floorf(y); float u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); const float k = 1.f / 4294967295.f;
  float a = hh(i, j, z) * k, b = hh(i + 1, j, z) * k, c = hh(i, j + 1, z) * k, d = hh(i + 1, j + 1, z) * k; return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; }
static float fbm(float x, float y, int z, int n) { float a = .5f, s = 0, t = 0; for (int i = 0; i < n; i++) { s += a * v3(x, y, z + i); t += a; a *= .5f; x = x * 2.03f + 7.1f; y = y * 2.03f + 3.7f; } return s / t; }
static inline float cl(float v) { return v < 0 ? 0 : v > 1 ? 1 : v; }
static inline float sm(float a, float b, float v) { v = cl((v - a) / (b - a)); return v * v * (3 - 2 * v); }

// Long, wandering cracks that run up the trunk, with plates between them.
static float ridge(float u, float v, int z) { float w = fbm(u * .5f, v * .16f, z + 9, 3) * 1.9f; float a = fabsf(v3(u * .9f + w, v * .105f, z) * 2 - 1), b = fabsf(v3(u * 2.1f + w * 1.3f, v * .30f, z + 3) * 2 - 1), c = fabsf(v3(u * .5f, v * .55f + w, z + 7) * 2 - 1); return (1 - powf(1 - a, 3.2f)) * .60f + (1 - powf(1 - b, 2)) * .24f + (1 - powf(1 - c, 6)) * .10f + fbm(u * 5, v * 2.6f, z + 5, 4) * .26f - .10f; }
static inline float fade(float Z) { return expf(-(Z - 2.8f) / 2.3f); }             // into the dark
static inline float air(float Z) { Z -= 2.8f; return Z < 0 ? 1 : expf(-Z / 7.5f); } // through the mist
int main(int c, char **v) {
  FILE *f = fopen(v[1], "rb"); int n, np; fread(&n, 4, 1, f); fread(&np, 4, 1, f); Rod *rod = malloc(n * sizeof(Rod)); fread(rod, sizeof(Rod), n, f); fclose(f);
  int W = atoi(v[3]), H = atoi(v[4]); float px = atof(v[5]), zn = atof(v[6]), zf = atof(v[7]); int ground = atoi(v[8]); float bz = atof(v[9]), X0 = atof(v[10]), Y0 = atof(v[11]); // how far towards us the light is, seen from these trunks
  float *I = calloc((size_t)W * H * 5, 4); const float ll = 1 / sqrtf(.86f + bz * bz), lx = .92f * ll, ly = -.10f * ll, lz = bz * ll, M[3] = {-.95f, .22f, .06f};
  #define HANG(x, y) ((.55f + .45f * expf(-powf(((y) - 215) / 120, 2))) * (.45f + .85f * fbm((x) * .008f, (y) * .012f, 40, 5)))
  if (ground) {
    #pragma omp parallel for schedule(dynamic, 4)
    for (int j = 0; j < H; j++) for (int i = 0; i < W; i++) {
      float x = (i + .5f) / px - X0, y = (j + .5f) / px - Y0, *o = I + (j * W + i) * 5, hump = (fbm(x * .012f, 3, 80, 3) - .5f) * 9, below = y - HY - hump; o[4] = 1; o[3] = HANG(x, y); if (below <= .4f) continue;
      float Z = F * EYE / below, X = (x - CX) * Z / F; if (Z > 60) Z = 60; float cell = 1 / (px * F / (Z * Z) * EYE + 1e-3f), e = .012f + cell * .5f;
      #define G(a, b) (fbm((a) * 4.5f, (b) * 4.5f, 100, 6) + .55f * fabsf(fbm((a) * 17, (b) * 17, 120, 4) * 2 - 1))
      float h0 = G(X, Z), hx = G(X + e, Z), hz = G(X, Z + e), fine = 1 / (1 + cell * 9), k = .10f * fine / e, nx = -(hx - h0) * k, nz = -(hz - h0) * k, q = 1 / sqrtf(nx * nx + 1 + nz * nz), ny = q; nx *= q; nz *= q; float al = .05f + .85f * h0 * h0, far = expf(-fmaxf(0, Z - 4.2f) / 2.4f);
      o[0] = al * cl(nx * M[0] + ny * M[1] - nz * M[2] * .3f) * .16f * fade(Z); o[1] = al * cl(-nx * .8f + ny * .42f) * .8f * far; o[2] = al * cl(nx * .8f + ny * .42f) * .8f * far; float T = air(Z); o[3] = o[3] * (1 - T); }
  }
  for (int q = 0; q < n; q++) {
    Rod r = rod[q]; float Zm = (r.az + r.bz) / 2; if (Zm < zn || Zm >= zf) continue;
    float ax = CX + r.ax * F / r.az, ay = HY - (r.ay - EYE) * F / r.az, ar = r.ar * F / r.az, bx = CX + r.bx * F / r.bz, by = HY - (r.by - EYE) * F / r.bz, br = r.br * F / r.bz;
    float R = fmaxf(ar, br) * 1.12f + 1 / px; int x0 = (fminf(ax, bx) - R + X0) * px, x1 = (fmaxf(ax, bx) + R + X0) * px + 1, y0 = (fminf(ay, by) - R + Y0) * px, y1 = (fmaxf(ay, by) + R + Y0) * px + 1; if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0; if (x1 > W) x1 = W; if (y1 > H) y1 = H; if (x0 >= x1 || y0 >= y1) continue;
    float dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy + 1e-9f, len = sqrtf(l2), tx = dx / len, ty = dy / len, wl = sqrtf((r.bx - r.ax) * (r.bx - r.ax) + (r.by - r.ay) * (r.by - r.ay)), big = sm(1.2f, 9, R), T = air(Zm), D = fade(Zm); int seed = r.seed; float moon = .42f + .95f * sm(.25f, .75f, v3(r.seed * 3.7f, 5, 71)), grain = .75f + .7f * ((seed * 37 % 100) / 100.f), pale = .75f + .55f * ((seed * 61 % 100) / 100.f);
    #pragma omp parallel for if ((x1 - x0) * (y1 - y0) > 20000)
    for (int j = y0; j < y1; j++) for (int i = x0; i < x1; i++) {
      float x = (i + .5f) / px - X0, y = (j + .5f) / px - Y0, tt = ((x - ax) * dx + (y - ay) * dy) / l2, t = cl(tt), rr = r.kind > .5f ? ar * sqrtf(fmaxf(.02f, 4 * t * (1 - t))) * (1.15f - .3f * t) : ar + (br - ar) * t, ex = x - ax - dx * t, ey = y - ay - dy * t, d = sqrtf(ex * ex + ey * ey), s0 = r.s + wl * tt, side = ex * -ty + ey * tx;
      float rough = 1 + big * .09f * (fbm(s0 * 7 + (side > 0 ? 50 : 0), r.seed, seed, 3) - .5f) * 2 + big * .10f * (fbm(s0 * 1.6f + (side > 0 ? 90 : 0), r.seed, seed + 4, 2) - .5f) * 2, a = cl((rr * rough - d) * px + .5f) * (rr * px < .5f ? fminf(1, rr * px * 2) : 1); if (a <= .003f) continue;
      if (r.kind > .5f) { // seed is which way it faces, and tone how much light it gets
        float *o = I + (j * W + i) * 5, lx0 = cosf(r.seed) * .75f, ly0 = .35f + .3f * sinf(r.seed * 3), lz0 = .5f, rib = .72f + .28f * fminf(1, fabsf(side) / fmaxf(rr, .001f) * 3), dap = .10f + 1.0f * sm(.42f, .70f, fbm(x * .013f + 7, r.az * 3, 47, 3)), g[4];
        g[0] = r.tone * rib * powf(cl(lx0 * M[0] + ly0 * M[1] + lz0 * .25f), 1.2f) * dap * .62f * fmaxf(D, .40f); g[1] = r.tone * rib * (.10f + .60f * cl(-lx0 * lx + lz0 * .3f)) * .50f; g[2] = r.tone * rib * (.10f + .60f * cl(lx0 * lx + lz0 * .3f)) * .50f; g[3] = 0;
        for (int k = 0; k < 4; k++) o[k] += (g[k] - o[k]) * a; o[4] += (1 - o[4]) * a; continue; }
      float u = side / fmaxf(rr * rough, .001f); if (u > 1) u = 1; if (u < -1) u = -1; float nz = sqrtf(1 - u * u), nx = -ty * u, ny = -(tx * u), bark = .5f, *o = I + (j * W + i) * 5, Z = r.az;
      if (big > 0) { float th = asinf(u) * (rr * Z / F) * 26 * grain + r.seed * 13, s = s0 * 26 * grain, e = .10f, b0 = ridge(th, s, seed), b1 = ridge(th + e, s, seed), b2 = ridge(th, s + e, seed), gu = (b1 - b0) / e * .70f * big, gs = (b2 - b0) / e * .70f * big; bark = b0;
        nx += ty * gu * nz - tx * gs; ny += tx * gu * nz + ty * gs; float qn = 1 / sqrtf(nx * nx + ny * ny + nz * nz); nx *= qn; ny *= qn; nz *= qn; }
      float al = (.08f + .92f * bark) * pale, foot = .35f + .65f * sm(-.05f, .9f, EYE - (y - HY) * Z / F); // darker down by the ground
      float g[4]; g[0] = al * (powf(cl(nx * M[0] + ny * M[1] + nz * M[2]), 1.35f) * 1.25f + .010f * nz) * D * moon * (r.s >= 0 && Zm > 0 && fabsf(tx) > .7f ? .75f : .12f + .88f * sm(392, 150, y) * (.30f + .70f * sm(-175, 95, y))) * (.35f + 1.1f * sm(.30f, .70f, fbm(x * .010f + seed, y * .011f, 44, 3)));
      g[1] = al * cl(-nx * lx + ny * ly + nz * lz); g[2] = al * cl(nx * lx + ny * ly + nz * lz); g[3] = HANG(x, y) * (1 - T);
      for (int k = 0; k < 4; k++) o[k] += (g[k] - o[k]) * a; o[4] += (1 - o[4]) * a; }
  }
  f = fopen(v[2], "wb"); fwrite(I, 4, (size_t)W * H * 5, f); fclose(f); return 0;
}
