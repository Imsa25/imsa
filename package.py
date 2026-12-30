"""Construire un paquet IMSA à partir du module compilé et de ses ressources."""
import json
import os
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

root = Path(__file__).resolve().parent
for slug in sys.argv[1:]:
    source = root / "sources" / ("fr.imsa." + slug)
    info = json.loads((source / "res/source.json").read_text())["info"]
    assert info["id"] == source.name
    target = Path(os.environ.get("CARGO_TARGET_DIR", source / "target"))
    wasm = target / "wasm32-unknown-unknown/release" / (slug + ".wasm")
    output = source.parent / f"{source.name}-v{info['version']}.aix"
    files = [wasm, source / "res/source.json", source / "res/icon.png"]
    filters = source / "res/filters.json"
    if filters.exists():
        json.loads(filters.read_text())
        files.append(filters)
    data = [(f.name if f != wasm else "main.wasm", f.read_bytes()) for f in files]
    with ZipFile(output, "w", ZIP_DEFLATED) as z:
        for name, content in data:
            z.writestr("Payload/" + name, content)
    print(output.name)
