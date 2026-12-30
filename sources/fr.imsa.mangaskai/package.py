from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import json
root = Path(__file__).resolve().parent
info = json.loads((root / "res/source.json").read_text(encoding="utf-8-sig"))["info"]
dest = root.parent / f"{info['id']}-v{info['version']}.aix"
with ZipFile(dest, "w", ZIP_DEFLATED) as z:
    z.write(root / "target/wasm32-unknown-unknown/release/mangaskai.wasm", "Payload/main.wasm")
    for name in ("source.json", "icon.png"):
        z.write(root / "res" / name, "Payload/" + name)
print(dest)

