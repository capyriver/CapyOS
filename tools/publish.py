"""Copy the public static site into the build output directory."""
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VERSION = sys.argv[1] if len(sys.argv) > 1 else "5.0.0.0"
SITE = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else ROOT / "site"
SOURCE = ROOT / "site-src"

if SITE.exists():
    shutil.rmtree(SITE)
shutil.copytree(SOURCE, SITE, ignore=shutil.ignore_patterns("package-lock.json", "package.json"))
for page in SITE.glob("*.html"):
    page.write_text(page.read_text(encoding="utf-8").replace("{{VERSION}}", VERSION), encoding="utf-8")
binary = ROOT / "dist" / f"CapyOS-{VERSION}.exe"
if binary.is_file():
    shutil.copy2(binary, SITE / binary.name)
print(f"Static site ready: {SITE}")