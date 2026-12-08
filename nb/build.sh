#!/bin/sh
# NotchBar build (Windows x64). Needs Zig as a C compiler:  python -m pip install ziglang
# usage: sh build.sh [python-executable]
set -e
PY="${1:-python}"
cd "$(dirname "$0")/src"
cat q1.c q2.c q3.c q3b.c q4.c q5.c q6.c q6b.c q7.c q8.c > main.c
"$PY" -m ziglang cc -target x86_64-windows-gnu -O2 -s -Wl,--subsystem,windows -o "${OUT:-../NotchBar.exe}" \
  main.c logic.c conv.c res.rc \
  -lgdiplus -lwinhttp -lgdi32 -luser32 -lshell32 -lshlwapi -ladvapi32 -ldwmapi -lole32 -luuid -lwinmm \
  -lmfplat -lmfreadwrite -lmfuuid -ld3d11 -ldxgi -lsetupapi -lwtsapi32 -lcomdlg32 -lcrypt32 -lws2_32
echo "built: ${OUT:-../NotchBar.exe}"
