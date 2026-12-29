/* A black hole, by following light backwards along its bent paths (Schwarzschild) until it falls in, escapes, or has met
   the disc of glowing gas three times. The gas itself isn't drawn here: this is only where on the disc each point of the
   picture sees, and how bright gas would look there, so that whatever's showing it can make the gas go round for ever.
   cc -O3 -march=native -ffast-math -fopenmp hole.c -o hole -lm ; ./hole HALFWIDTH HALFHEIGHT SCALE SAMPLES out.raw
   Out come seven floats for each point: where it first crosses the disc (x, z), where it crosses next (x, z), and how
   bright the first, second and later crossings are. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define PI 3.14159265f
int main(int c, char **v) {
  float hw = atof(v[1]), hh = atof(v[2]), K = atof(v[3]); int SS = atoi(v[4]), W = 2 * hw * K, H = 2 * hh * K; const float unit = 18.4f, inc = 84.2f * PI / 180, rin = 5.7f, rout = 15.5f; float *o = calloc((size_t) W * H * 7, 4);
  #pragma omp parallel for schedule(dynamic, 2)
  for (int j = 0; j < H; j++) for (int i = 0; i < W; i++) { float *z = o + ((size_t) j * W + i) * 7; int met[2] = {0, 0}; for (int s = 0; s < SS * SS; s++) {
    float x = ((i + (s % SS + .5f) / SS) / K - hw) / unit, y = -((j + (s / SS + .5f) / SS) / K - hh) / unit;
    /* the camera looks almost along the disc, tipped down by a few degrees */
    float ci = cosf(inc), si = sinf(inc); float p[3] = {x, y * si + 60 * ci, -y * ci + 60 * si}, d[3] = {0, -ci, -si}; float hx = p[1] * d[2] - p[2] * d[1], hy = p[2] * d[0] - p[0] * d[2], hz = p[0] * d[1] - p[1] * d[0], h2 = hx * hx + hy * hy + hz * hz; int times = 0; if (p[1] < 0) { times = 1; z[0] += x; z[1] += 40; met[0]++; } /* already under the disc */
    for (int n = 0; n < 1400; n++) {
      float r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2], r = sqrtf(r2); if (r < 2.02f || (r > 66 && n > 10)) break; float dt = r < 4 ? .025f * r : r > 24 ? .06f * r : .035f * r; float a = -3 * h2 / (r2 * r2 * r), q[3] = {p[0], p[1], p[2]};
      for (int k = 0; k < 3; k++) { d[k] += .5f * dt * a * p[k]; p[k] += dt * d[k]; } r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2]; a = -3 * h2 / (r2 * r2 * sqrtf(r2)); for (int k = 0; k < 3; k++) d[k] += .5f * dt * a * p[k];
      if (q[1] * p[1] < 0) { float t = q[1] / (q[1] - p[1]), cx = q[0] + (p[0] - q[0]) * t, cz = q[2] + (p[2] - q[2]) * t, R = sqrtf(cx * cx + cz * cz); int m = times++; if (m < 2) { float lim = R > 40 ? 40 / R : 1; z[m * 2] += cx * lim; z[m * 2 + 1] += cz * lim; met[m]++; }
        if (R > rin && R < rout) {
          float phi = atan2f(cz, cx), vel = 1 / sqrtf(R - 2), L = sqrtf(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]), along = (-sinf(phi) * d[0] + cosf(phi) * d[2]) / L; float g = sqrtf(1 - 2 / R) * sqrtf(1 - vel * vel) / (1 - vel * along), fade = 1 - expf(-(R - rin) * 1.5f); fade *= powf(1 - (R - rin) / (rout - rin), 1.5f); float glow = powf(rin / R, 1.7f) * powf(g, 3.2f) * 5.2f;
          z[4 + (m < 2 ? m : 2)] += fade * glow / (SS * SS); } } }
    } for (int m = 0; m < 2; m++) if (met[m]) { z[m * 2] /= met[m]; z[m * 2 + 1] /= met[m]; } else z[m * 2] = z[m * 2 + 1] = 1e9f; }
  FILE *f = fopen(v[5], "wb"); fwrite(o, 28, (size_t) W * H, f); fclose(f); return 0; }
