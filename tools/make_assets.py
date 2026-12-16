#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): bússola de latão
desmagnetizada — a agulha gira do norte até o desvio da demo (157°) e a tabela de desvios aparece ao lado."""
from PIL import Image, ImageDraw, ImageFont
import math, os
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460
def fonte(tam, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()
DESVIOS = [("critico", "bucket/backups publico", (255, 135, 135)),
           ("alto", "servico/api replicas 3→5", (255, 169, 77)),
           ("alto", "servico/api imagem :latest", (255, 169, 77)),
           ("alto", "banco tamanho xlarge", (255, 169, 77)),
           ("medio", "servidor/temporario extra", (255, 212, 59)),
           ("alto", "fila/jobs ausente", (255, 169, 77))]
def cena(quadro=11):
    img = Image.new("RGB", (W, H), (13, 20, 28)); d = ImageDraw.Draw(img)
    d.text((410, 38), "ARA 771 · Drift Detector", font=fonte(28, True), fill=(230, 221, 196), anchor="mm")
    d.text((410, 68), "bússola desmagnetizada — a infra real divergindo do código",
           font=fonte(15), fill=(157, 178, 192), anchor="mm")
    cx, cy, r = 205, 255, 140
    d.ellipse([cx-r, cy-r, cx+r, cy+r], fill=(22, 34, 44), outline=(201, 164, 74), width=5)
    d.ellipse([cx-r+24, cy-r+24, cx+r-24, cy+r-24], outline=(61, 85, 104), width=1)
    for graus in range(0, 360, 30):
        a = math.radians(graus)
        d.line([cx+(r-12)*math.sin(a), cy-(r-12)*math.cos(a),
                cx+r*math.sin(a), cy-r*math.cos(a)], fill=(201, 164, 74), width=2)
    for rotulo, graus, cor in [("N", 0, (255, 107, 94)), ("L", 90, (230, 221, 196)),
                               ("S", 180, (230, 221, 196)), ("O", 270, (230, 221, 196))]:
        a = math.radians(graus)
        d.text((cx+(r-32)*math.sin(a), cy-(r-32)*math.cos(a)), rotulo,
               font=fonte(24, True), fill=cor, anchor="mm")
    # norte verdadeiro tracejado
    for t in range(0, 110, 16):
        d.line([cx, cy-t, cx, cy-t-8], fill=(105, 219, 124), width=2)
    desvio = round(min(quadro, 11) / 11 * 157)  # desvio real da demo
    a = math.radians(desvio)
    px, py = cx + 112*math.sin(a), cy - 112*math.cos(a)
    qx, qy = cx - 82*math.sin(a), cy + 82*math.cos(a)
    d.polygon([(px, py), (cx-13*math.cos(a), cy-13*math.sin(a)),
               (cx+13*math.cos(a), cy+13*math.sin(a))], fill=(212, 58, 46))
    d.line([cx, cy, qx, qy], fill=(230, 221, 196), width=9)
    d.ellipse([cx-12, cy-12, cx+12, cy+12], fill=(201, 164, 74), outline=(122, 92, 30), width=3)
    d.text((cx, 428), f"agulha a {desvio}° do norte", font=fonte(16, True),
           fill=(230, 221, 196), anchor="mm")
    # tabela de desvios
    d.rounded_rectangle([400, 110, 790, 396], radius=10, fill=(19, 30, 41), outline=(61, 85, 104), width=2)
    d.text((420, 136), "Desvios detectados", font=fonte(19, True), fill=(230, 221, 196))
    for i, (sev, texto, cor) in enumerate(DESVIOS):
        if i > quadro:
            break
        y = 172 + i * 36
        d.text((420, y), sev, font=fonte(14, True), fill=cor)
        d.text((492, y), texto, font=fonte(14), fill=(230, 221, 196))
    d.text((595, 428), "severidade + causa provável · 127.0.0.1:7710",
           font=fonte(14), fill=(157, 178, 192), anchor="mm")
    return img
def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena().save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q) for q in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=200, loop=0)
    print("print.png e demo.gif gerados")
if __name__ == "__main__":
    main()
