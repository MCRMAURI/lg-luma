#!/usr/bin/env python3
"""Falla si el IPK puede tocar algo fuera de MCR Luma Test al instalarse."""
import io, json, sys, tarfile

ID = "com.mcrmauri.luma.test"

def members(path):
    data = open(path, "rb").read()
    assert data[:8] == b"!<arch>\n", "no es un IPK"
    pos = 8
    while pos < len(data):
        name = data[pos:pos + 16].decode().strip().rstrip("/")
        size = int(data[pos + 48:pos + 58])
        yield name, data[pos + 60:pos + 60 + size]
        pos += 60 + size + size % 2

def check(path):
    parts = dict(members(path))
    with tarfile.open(fileobj=io.BytesIO(parts["control.tar.gz"])) as tar:
        names = [m.name.removeprefix("./") for m in tar.getmembers() if m.isfile()]
        assert names == ["control"], f"scripts de instalación inesperados: {names}"
        control = tar.extractfile(tar.getmembers()[-1]).read().decode()
    assert f"Package: {ID}\n" in control, "Package incorrecto"
    allowed = (f"usr/palm/applications/{ID}", f"usr/palm/packages/{ID}")
    appinfo = None
    with tarfile.open(fileobj=io.BytesIO(parts["data.tar.gz"])) as tar:
        for member in tar.getmembers():
            name = member.name.removeprefix("./").strip("/")
            inside = any(name == a or name.startswith(a + "/") for a in allowed)
            parent = member.isdir() and any(a.startswith(name + "/") for a in allowed)
            assert ".." not in name.split("/") and (inside or parent or name in ("", ".")), f"ruta ajena: {name}"
            assert member.isfile() or member.isdir(), f"enlace o archivo especial: {name}"
            if name == f"{allowed[0]}/appinfo.json":
                appinfo = json.load(tar.extractfile(member))
    assert appinfo and appinfo["id"] == ID, "appinfo.json incorrecto"
    assert "home" not in appinfo.get("appCategory", []), "se declara como Home"
    print("IPK verificado:", path)

check(sys.argv[1])
