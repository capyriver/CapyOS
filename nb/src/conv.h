#pragma once
/* BGRA -> NV12 (BT.709 limited range) with high-quality downscale; portable, thread-partitionable */
typedef struct {
  int sw, sh, ow, oh, f, mw, mh, direct;
  unsigned char* mid; int* xo; int* xw; int* yo; int* yw;
  const unsigned char* src; int sp; unsigned char* dst;
} Conv;
typedef struct { int w, h, hx, hy; unsigned char* px; unsigned char* inv; } CurImg; /* premultiplied BGRA + invert mask */
int  conv_init(Conv* c, int sw, int sh, int ow, int oh);
void conv_free(Conv* c);
void conv_part(Conv* c, int stage, int idx, int n);  /* stage 0: integer pre-downscale, stage 1: resample + NV12 */
void nv12_blend(unsigned char* dst, int ow, int oh, const CurImg* ci, int x, int y);
