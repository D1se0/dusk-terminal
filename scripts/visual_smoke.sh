#!/bin/bash
# Prueba visual de humo (Linux): arranca Dusk en un X virtual, teclea, captura y
# comprueba por píxeles que se ve lo esperado. Requiere: Xvfb xdotool imagemagick python3-pil.
# Uso: scripts/visual_smoke.sh [ruta/al/binario]
set -u
BIN=${1:-target/release/dusk}
OUT=${OUT:-/tmp/dusk-visual}; mkdir -p "$OUT"; rm -f "$OUT"/*.png
D=:97; export DISPLAY=$D
CFG=$(mktemp -d)
Xvfb $D -screen 0 1280x800x24 >/dev/null 2>&1 & XPID=$!
sleep 1
LIBGL_ALWAYS_SOFTWARE=1 DUSK_CONFIG_DIR=$CFG SHELL=/bin/bash "$BIN" >"$OUT/dusk.log" 2>&1 & PID=$!
trap 'kill $PID $XPID 2>/dev/null; rm -rf "$CFG"' EXIT
sleep 4
W=$(xdotool search --name Dusk | head -1)
fail=0
check() { if [ "$2" = ok ]; then echo "  OK   $1"; else echo "  FALLO $1"; fail=1; fi; }
kill -0 $PID 2>/dev/null; check "la app arranca y sigue viva" $([ $? = 0 ] && echo ok || echo no)
xdotool windowfocus "$W"; xdotool mousemove 640 400; sleep 1
xdotool type --delay 20 "printf '\\e[48;2;255;0;0m  \\e[0m ROJO\\n'; echo prueba-visual"; xdotool key Return; sleep 1
import -window root "$OUT/1_texto.png"
xdotool key ctrl+shift+p; sleep 0.5; xdotool type --delay 30 "operator"; sleep 0.6; xdotool key Return; sleep 1
import -window root "$OUT/2_operator.png"
# F1 por código de tecla (xdotool "key F1" antepone Alt en este Xvfb).
xdotool key 67; sleep 1; import -window root "$OUT/4_atajos.png"; xdotool key Escape; sleep 0.5
xdotool key ctrl+comma; sleep 1; import -window root "$OUT/3_ajustes.png"
python3 - "$OUT" <<'PY' || fail=1
import sys
from PIL import Image
o=sys.argv[1]
def px(im,pred):
    d=im.load(); w,h=im.size
    return sum(1 for y in range(0,h,2) for x in range(0,w,2) if pred(d[x,y][:3]))
a=Image.open(o+"/1_texto.png").convert("RGB")
b=Image.open(o+"/2_operator.png").convert("RGB")
d4=Image.open(o+"/4_atajos.png").convert("RGB")
c=Image.open(o+"/3_ajustes.png").convert("RGB")
res=[]
res.append(("bloque rojo truecolor dibujado", px(a,lambda p:p[0]>240 and p[1]<20 and p[2]<20)>20))
res.append(("texto claro sobre fondo oscuro", px(a,lambda p:sum(p)>650)>200))
res.append(("tema por defecto Claude Ash (acento naranja)", px(a,lambda p:abs(p[0]-217)<8 and abs(p[1]-119)<8 and abs(p[2]-87)<8)>20))
res.append(("fondo gris cálido, sin multicolor", px(a,lambda p:abs(p[0]-0x25)<10 and abs(p[1]-0x24)<10 and abs(p[2]-0x22)<10)>20000))
res.append(("tema Operator aplicado (acento verde)", px(b,lambda p:abs(p[0]-95)<8 and abs(p[1]-185)<8 and abs(p[2]-138)<8)>20))
res.append(("chuleta de atajos (F1) visible", d4.tobytes()!=b.tobytes() and px(d4,lambda p:p[1]>p[0]+40 and p[1]>150)>20))
res.append(("panel de ajustes visible (distinto al anterior)", px(c,lambda p:True)>0 and c.tobytes()!=b.tobytes()))
bad=0
for n,ok in res:
    print("  %s %s"%("OK  " if ok else "FALLO",n)); bad+=not ok
sys.exit(1 if bad else 0)
PY
echo "capturas en $OUT"; exit $fail
