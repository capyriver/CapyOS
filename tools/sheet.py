import sys
from PIL import Image, ImageDraw
src, out, start, end, step, cols, cw = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), int(sys.argv[6]), int(sys.argv[7])
crop = (0, 340, 720, 1000)
if len(sys.argv) > 8: crop = tuple(int(v) for v in sys.argv[8].split(','))
fr = list(range(start, end + 1, step))
ch = int(cw * (crop[3]-crop[1]) / (crop[2]-crop[0]))
rows = (len(fr) + cols - 1) // cols
sheet = Image.new('RGB', (cols * cw, rows * ch))
d = ImageDraw.Draw(sheet)
for i, n in enumerate(fr):
    im = Image.open(f"{src}/f{n:04d}.jpg").crop(crop).resize((cw, ch), Image.LANCZOS)
    x, y = (i % cols) * cw, (i // cols) * ch
    sheet.paste(im, (x, y)); d.text((x + 4, y + 4), str(n), fill=(255, 255, 0))
sheet.save(out, quality=88)
