// Thunderclouds as a real volume, lit from inside by lightning, with something enormous in the way. gcc -O3 -march=native -ffast-math -fopenmp storm.c -lm
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static float T[1 << 16];
static inline float h3(int x, int y, int z) { unsigned h = (unsigned)x * 73856093u ^ (unsigned)y * 19349663u ^ (unsigned)z * 83492791u; h ^= h >> 13; h *= 0x5bd1e995; h ^= h >> 15; return T[h & 65535]; }
static inline float cl(float a, float b, float x) { return x < a ? a : x > b ? b : x; }
static inline float sm(float a, float b, float x) { x = cl(0, 1, (x - a) / (b - a)); return x * x * (3 - 2 * x); }
#define M(u, w, t) ((u) + ((w) - (u)) * (t))
static float noise(float px, float py, float pz) { int x = (int)floorf(px), y = (int)floorf(py), z = (int)floorf(pz); float a = px - x, b = py - y, c = pz - z; a = a * a * (3 - 2 * a); b = b * b * (3 - 2 * b); c = c * c * (3 - 2 * c); return M(M(M(h3(x, y, z), h3(x + 1, y, z), a), M(h3(x, y + 1, z), h3(x + 1, y + 1, z), a), b), M(M(h3(x, y, z + 1), h3(x + 1, y, z + 1), a), M(h3(x, y + 1, z + 1), h3(x + 1, y + 1, z + 1), a), b), c); }
static float fbm(float x, float y, float z, int n) { float s = 0, k = .5f; for (int i = 0; i < n; i++) { s += k * noise(x, y, z); k *= .52f; float nx = (.00f * x + .80f * y + .60f * z) * 2.07f + 3.1f, ny = (-.80f * x + .36f * y - .48f * z) * 2.07f + 1.7f, nz = (-.60f * x - .48f * y + .64f * z) * 2.07f + 5.3f; x = nx; y = ny; z = nz; } return s; }
static float Y0;
static float density(float X, float Y, float Q, int sea) { float w = fbm(X / 210 + 9, Y / 150, Q / 210, 2) - .4f; float b = fbm(X / 150 + w * 1.1f, Y / 105 + w * .9f + 4, Q / 150 + 7, 7); float edge = sea ? sm(268, 120, Y) * .17f - .34f * sm(120, 262, Y) - .05f : .10f * cl(0, 1, fabsf(Y - 200) / 200); float dd = sm(.47f - edge, .70f - edge, b); if (dd <= 0) return .008f; float u1 = (.36f * X + .48f * Y - .80f * Q) / 34 + w * 6, u2 = (-.80f * X + .60f * Y) / 34 + w * 5, u3 = (.48f * X + .64f * Y + .60f * Q) / 34; float puff = 1 - fabsf(2 * (fbm(u1, u2, u3, 4) / .92f) - 1) * 2.1f; puff = cl(0, 1, puff); return dd * (.35f + 1.35f * puff * puff + .3f * puff) + .008f; }
/* The solid parts of one row, [w] wide, at steps of [S], [D] deep at steps of [Z] starting from [z0]. */
static void solid(float *obj, int w, int D, float S, float Z, float z0, float Y, const float *C, int nc) {
  for (int k = 0; k < w * D; k++) obj[k] = 1e9f;
  for (int i = 0; i < nc; i++) { const float *q = C + i * 10; float sq = q[8], bl = q[9], m = fmaxf(q[3], q[7]) + 12; if (Y < fminf(q[1], q[5]) - m || Y > fmaxf(q[1], q[5]) + m) continue; float mz = fmaxf(q[3], q[7]) / fminf(sq, 1) + 12; int x0 = cl(0, w - 1, (fminf(q[0], q[4]) - m) / S), x1 = cl(0, w - 1, (fmaxf(q[0], q[4]) + m) / S), a = cl(0, D - 1, (fminf(q[2], q[6]) - mz - z0) / Z), b = cl(0, D - 1, (fmaxf(q[2], q[6]) + mz - z0) / Z); float dx = q[4] - q[0], dy = q[5] - q[1], dz = (q[6] - q[2]) * sq, dd = dx * dx + dy * dy + dz * dz + 1e-6f;
    for (int z = a; z <= b; z++) for (int x = x0; x <= x1; x++) { float px = (x + .5f) * S - q[0], py = Y - q[1], pz = (z0 + z * Z - q[2]) * sq; float t = cl(0, 1, (px * dx + py * dy + pz * dz) / dd); float ex = px - dx * t, ey = py - dy * t, ez = pz - dz * t; float r = q[3] + (q[7] - q[3]) * t, e = sqrtf(ex * ex + ey * ey + ez * ez) - r; float *o = obj + z * w + x; if (*o > 1e8f) *o = e; else { float h = fmaxf(bl - fabsf(*o - e), 0) / bl; *o = fminf(*o, e) - h * h * bl * .25f; } } } }
int main(int c, char **a) { // storm W H D scale zstep seed sea lights.bin(nl) caps.bin(nc) out.bin top ; everything in world units of 1100 x 400
  int W = atoi(a[1]), H = atoi(a[2]), D = atoi(a[3]); float S = atof(a[4]), Z = atof(a[5]); int seed = atoi(a[6]), sea = atoi(a[7]), nl = atoi(a[9]), nc = atoi(a[11]); srand(seed); for (int i = 0; i < 65536; i++) T[i] = rand() / (float)RAND_MAX;
  float *L = malloc(nl * 20 + 4), *C = malloc(nc * 40 + 4); FILE *f = fopen(a[8], "rb"); if (!f || (int)fread(L, 20, nl, f) != nl) return 1; fclose(f); f = fopen(a[10], "rb"); if (!f || (int)fread(C, 40, nc, f) != nc) return 2; fclose(f);
  Y0 = atof(a[13]); const float G = 1.7f, GZ = 380.f / 64; int w2 = W * S / G, h2 = H * S / G, d2 = 64; size_t n2 = (size_t)w2 * h2 * d2; float *e2 = malloc(n2 * 4), *l2 = malloc(n2 * 4), *out = calloc((size_t)W * H * (nl + 1), 4);
  #pragma omp parallel
  { float *o = malloc((size_t)w2 * d2 * 4);
    #pragma omp for schedule(dynamic, 1)
    for (int y = 0; y < h2; y++) { float Y = Y0 + (y + .5f) * G; solid(o, w2, d2, G, GZ, .5f * GZ, Y, C, nc); for (int z = 0; z < d2; z++) for (int x = 0; x < w2; x++) e2[((size_t)z * h2 + y) * w2 + x] = density((x + .5f) * G, Y, (z + .5f) * GZ, sea) * .022f + .6f * cl(0, 1, .5f - o[z * w2 + x] / G); } free(o); }
  float *all = malloc(n2 * 4 * nl);
  for (int i = 0; i < nl; i++) { float *q = L + i * 5; 
    #pragma omp parallel for schedule(dynamic, 1)
    for (int z = 0; z < d2; z++) for (int y = 0; y < h2; y++) for (int x = 0; x < w2; x++) { float X = (x + .5f) * G, Y = Y0 + (y + .5f) * G, Q = (z + .5f) * GZ; float dx = q[0] - X, dy = q[1] - Y, dz = q[2] - Q, m = sqrtf(dx * dx + dy * dy + dz * dz); int st = 128; float s = 0; float jit = h3(x * 3 + 1, y * 3 + 2, z * 3 + i); for (int k = 0; k < st; k++) { float t = (k + jit) / st; float fx = (X + dx * t) / G - .5f, fy = (Y - Y0 + dy * t) / G - .5f, fz = (Q + dz * t) / GZ - .5f; if (fx < 0 || fy < 0 || fz < 0 || fx >= w2 - 1 || fy >= h2 - 1 || fz >= d2 - 1) continue; int xx = fx, yy = fy, zz = fz; fx -= xx; fy -= yy; fz -= zz; const float *g = e2 + ((size_t)zz * h2 + yy) * w2 + xx; int A = w2, B = w2 * h2; s += M(M(M(g[0], g[1], fx), M(g[A], g[A + 1], fx), fy), M(M(g[B], g[B + 1], fx), M(g[A + B], g[A + B + 1], fx), fy), fz); } s *= m / st; l2[((size_t)z * h2 + y) * w2 + x] = q[4] / (m * m + q[3] * q[3]) * (expf(-s) + .22f * expf(-s * .28f)); }
    { float *b = malloc(n2 * 4); for (int pass = 0; pass < 2; pass++) { // evens out what's left of the steps
      #pragma omp parallel for
      for (int z = 0; z < d2; z++) for (int y = 0; y < h2; y++) for (int x = 0; x < w2; x++) { float s = 0, m = 0; for (int c = -1; c <= 1; c++) for (int v = -1; v <= 1; v++) for (int u = -1; u <= 1; u++) { int X = x + u, Y = y + v, Q = z + c; if (X < 0 || Y < 0 || Q < 0 || X >= w2 || Y >= h2 || Q >= d2) continue; float k = (u ? 1 : 2) * (v ? 1 : 2) * (c ? 1 : 2); s += k * l2[((size_t)Q * h2 + Y) * w2 + X]; m += k; } b[((size_t)z * h2 + y) * w2 + x] = s / m; }
      memcpy(l2, b, n2 * 4); } free(b); }
    memcpy(all + i * n2, l2, n2 * 4); }
  // Every pixel looks right through, with its own fine detail, worked out here and then forgotten.
  #pragma omp parallel
  { float *o = malloc((size_t)W * D * 4);
    #pragma omp for schedule(dynamic, 2)
    for (int y = 0; y < H; y++) { float Y = Y0 + (y + .5f) * S; solid(o, W, D, S, Z, 0, Y, C, nc); for (int x = 0; x < W; x++) { float Tm = 1; float *p = out + ((size_t)y * W + x) * (nl + 1); float X = (x + .5f) * S; float fx = cl(0, w2 - 1.001f, X / G - .5f), fy = cl(0, h2 - 1.001f, (Y - Y0) / G - .5f); int ix = fx, iy = fy; fx -= ix; fy -= iy; int A = w2, B = w2 * h2;
      for (int z = 0; z < D && Tm > .002f; z++) { float so = cl(0, 1, .5f - o[(size_t)z * W + x] / (1.5f * S)); if (so < 1) { float Q = z * Z; float al = 1 - expf(-density(X, Y, Q, sea) * .022f * Z * (1 - so)); float fz = cl(0, d2 - 1.001f, Q / GZ - .5f); int iz = fz; fz -= iz; size_t at = ((size_t)iz * h2 + iy) * w2 + ix; for (int i = 0; i < nl; i++) { const float *g = all + i * n2 + at; p[i] += Tm * al * M(M(M(g[0], g[1], fx), M(g[A], g[A + 1], fx), fy), M(M(g[B], g[B + 1], fx), M(g[A + B], g[A + B + 1], fx), fy), fz); } Tm *= 1 - al; } if (so > 0) { p[nl] += Tm * so; Tm *= 1 - so; } } } } free(o); }
  f = fopen(a[12], "wb"); fwrite(out, 4, (size_t)W * H * (nl + 1), f); fclose(f); return 0; }
