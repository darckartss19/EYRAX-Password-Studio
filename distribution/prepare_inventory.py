"""Prepare a manual beta artifact inventory; never download, publish or install."""
import argparse
import hashlib
import hmac
import json
import re
from pathlib import Path

PROJECT = "https://gitlab.com/eyrax-group/eyrax-password-studio"
MAX_ARTIFACT = 512 * 1024 * 1024
EXTENSIONS = {"android": ".apk", "windows-x86_64": ".zip"}


class InvalidInventory(ValueError):
    pass


def version_valid(value):
    if not isinstance(value, str) or len(value) > 64:
        return False
    if not re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)*)?", value):
        return False
    suffix = value.split("-", 1)
    return len(suffix) == 1 or all(not part.isdigit() or len(part) == 1 or part[0] != "0" for part in suffix[1].split("."))


def prepare(receipt, directory):
    if not isinstance(receipt, dict) or set(receipt) != {"project", "artifacts"} or receipt["project"] != PROJECT:
        raise InvalidInventory("El recibo debe identificar únicamente el proyecto y sus archivos.")
    items = receipt["artifacts"]
    if not isinstance(items, list) or not 1 <= len(items) <= len(EXTENSIONS):
        raise InvalidInventory("Incluye uno o dos paquetes, sin repetir plataforma.")
    try:
        root = Path(directory).resolve(strict=True)
        if not root.is_dir():
            raise InvalidInventory("La carpeta de paquetes no está disponible.")
        artifacts, platforms = [], set()
        for item in items:
            if not isinstance(item, dict) or set(item) != {"file", "platform", "version", "sha256"}:
                raise InvalidInventory("Los campos del paquete no son compatibles.")
            name, platform, version, expected = (item[key] for key in ("file", "platform", "version", "sha256"))
            if not all(isinstance(value, str) for value in (name, platform, version, expected)):
                raise InvalidInventory("Los metadatos del paquete deben ser texto.")
            if platform not in EXTENSIONS or platform in platforms:
                raise InvalidInventory("La plataforma no es compatible o está repetida.")
            if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,150}", name) or not name.endswith(EXTENSIONS[platform]):
                raise InvalidInventory("Usa un nombre simple con la extensión de su plataforma.")
            if not version_valid(version) or not re.fullmatch(r"[0-9a-fA-F]{64}", expected):
                raise InvalidInventory("La versión o el hash no son válidos.")
            path = root / name
            if path.is_symlink() or path.resolve(strict=True).parent != root or not path.is_file():
                raise InvalidInventory("El paquete debe ser un archivo regular de la carpeta indicada.")
            if not 0 < path.stat().st_size <= MAX_ARTIFACT:
                raise InvalidInventory("El paquete está vacío o excede 512 MiB.")
            digest, size = hashlib.sha256(), 0
            with path.open("rb") as stream:
                while chunk := stream.read(1024 * 1024):
                    size += len(chunk)
                    if size > MAX_ARTIFACT:
                        raise InvalidInventory("El paquete excede 512 MiB.")
                    digest.update(chunk)
            if not size or not hmac.compare_digest(digest.hexdigest(), expected.lower()):
                raise InvalidInventory("El archivo no coincide con el hash previamente verificado.")
            platforms.add(platform)
            artifacts.append({"file": name, "platform": platform, "version": version, "sha256": digest.hexdigest(), "bytes": size})
    except OSError as error:
        raise InvalidInventory("No se pudo leer un paquete local.") from error
    return {"schema": 1, "kind": "eyrax-manual-beta-inventory", "project": PROJECT, "automatic_installation": False, "signature_verified": False, "artifacts": artifacts}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        with args.receipt.open("rb") as stream:
            data = stream.read(65537)
        if len(data) > 65536:
            raise InvalidInventory("El recibo excede 64 KiB.")
        result = prepare(json.loads(data), args.directory)
        with args.output.open("x", encoding="utf-8") as stream:
            json.dump(result, stream, ensure_ascii=False, indent=2)
            stream.write("\n")
    except InvalidInventory as error:
        parser.error(str(error))
    except (OSError, UnicodeError, json.JSONDecodeError):
        parser.error("No se pudo leer el recibo o crear un inventario nuevo; no se sobrescribe un destino existente.")


if __name__ == "__main__":
    main()
