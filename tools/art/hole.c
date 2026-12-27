/* A black hole, by following light backwards along its bent paths (Schwarzschild) until it falls in, escapes, or meets
   the disc of glowing gas. Red is how much of the clock's colour to show and green how much white.
   cc -O3 -march=native -ffast-math -fopenmp hole.c -o hole -lm ; ./hole HALFWIDTH HALFHEIGHT SCALE FRAMES out.raw */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
static float h1(int k) { unsigned n = (unsigned) k; n = (n << 13) ^ n; return ((n * (n * n * 15731u + 789221u) + 1376312589u) & 0x7fffffffu) / 2147483648.f; }
static float vn(float x, float y, int px, int s) { int i = floorf(x), j = floorf(y); float a = x - i, b = y - j; a = a * a * (3 - 2 * a); b = b * b * (3 - 2 * b); int i0 = ((i % px) + px) % px, i1 = (i0 + 1) % px; float p = h1(i0 * 7919 + j * 104729 + s), q = h1(i1 * 7919 + j * 104729 + s), r = h1(i0 * 7919 + (j + 1) * 104729 + s), t = h1(i1 * 7919 + (j + 1) * 104729 + s); return (p + (q - p) * a) * (1 - b) + (r + (t - r) * a) * b; }
#define PI 3.14159265f
/* streaks of gas, sheared by going round faster near the middle */
static float gas(float r, float phi, float t) { float w = 1.9f / powf(r, 1.5f), a = (phi - w * t * 26) / (2 * PI); float s = 0, k = .5f; int n = 10; for (int o = 0; o < 5; o++) { s += k * vn(a * n, r * (1.6f + o * 2.6f) + a * 0, n, o * 977); n *= 2; k *= .56f; } float ring = .5f * vn(3, r * 7, 7, 5) + .5f * vn(5, r * 19, 7, 6); s = powf(s * (.55f + .95f * ring), 3.1f) * 3.4f; return s; }
int main(int c, char **v) {
  float hw = atof(v[1]), hh = atof(v[2]), K = atof(v[3]); int F = atoi(v[4]), W = 2 * hw * K, H = 2 * hh * K, SS = 3; const float unit = 18.4f, inc = 84.2f * PI / 180, rin = 5.7f, rout = 15.5f; float *o = calloc((size_t) W * H * 2 * F, 4);
  #pragma omp parallel for schedule(dynamic, 2)
  for (int j = 0; j < H; j++) for (int i = 0; i < W; i++) for (int s = 0; s < SS * SS; s++) {
    float x = ((i + (s % SS + .5f) / SS) / K - hw) / unit, y = -((j + (s / SS + .5f) / SS) / K - hh) / unit; if (x * x + y * y > 26 * 26) continue;
    /* the camera looks almost along the disc, tipped down by a few degrees */
    float ci = cosf(inc), si = sinf(inc); float p[3] = {x, y * si + 60 * ci, -y * ci + 60 * si}, d[3] = {0, -ci, -si}; float hx = p[1] * d[2] - p[2] * d[1], hy = p[2] * d[0] - p[0] * d[2], hz = p[0] * d[1] - p[1] * d[0], h2 = hx * hx + hy * hy + hz * hz, keep[8]; for (int f = 0; f < F; f++) keep[f] = 1;
    for (int n = 0; n < 900; n++) {
      float r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2], r = sqrtf(r2); if (r < 2.02f || (r > 66 && n > 10)) break; float dt = r < 4 ? .035f * r : r > 24 ? .06f * r : .045f * r; float a = -3 * h2 / (r2 * r2 * r), q[3] = {p[0], p[1], p[2]};
      for (int k = 0; k < 3; k++) { d[k] += .5f * dt * a * p[k]; p[k] += dt * d[k]; } r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2]; a = -3 * h2 / (r2 * r2 * sqrtf(r2)); for (int k = 0; k < 3; k++) d[k] += .5f * dt * a * p[k];
      if (q[1] * p[1] < 0) { float t = q[1] / (q[1] - p[1]), cx = q[0] + (p[0] - q[0]) * t, cz = q[2] + (p[2] - q[2]) * t, R = sqrtf(cx * cx + cz * cz); if (R > rin && R < rout) {
          float phi = atan2f(cz, cx), vel = 1 / sqrtf(R - 2), L = sqrtf(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]), along = (-sinf(phi) * d[0] + cosf(phi) * d[2]) / L; float g = sqrtf(1 - 2 / R) * sqrtf(1 - vel * vel) / (1 + vel * along * -1.0f), fade = 1 - expf(-(R - rin) * 1.5f); fade *= powf(1 - (R - rin) / (rout - rin), 1.5f); float glow = powf(rin / R, 1.7f) * powf(g, 3.2f) * 5.2f;
          for (int f = 0; f < F; f++) { float m = gas(R, phi, f * 1.0f), e = m * fade * glow, op = fmaxf(0, fminf(1, m * fade * 2.4f)); float *z = o + ((size_t) f * H * W + (size_t) j * W + i) * 2; z[0] += keep[f] * e / (SS * SS); z[1] += keep[f] * fmaxf(0, e - .8f) * .55f / (SS * SS); keep[f] *= 1 - op * .92f; } } }
    } }
  FILE *f = fopen(v[5], "wb"); fwrite(o, 8, (size_t) W * H * F, f); fclose(f); return 0; }
