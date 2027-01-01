"""Release target and base dependency contract checks."""
from __future__ import annotations
import json
from pathlib import Path
from toml_compat import loads as toml_loads
from release_contract_config import *
def parse_version(value: str) -> tuple[int, int, int]:
    match = VERSION_RE.fullmatch(value)
    if match is None:
        raise ValueError(f"invalid release version: {value}")
    return tuple(int(match.group(name)) for name in ("major", "minor", "patch"))


def release_contract(root: Path, target_version: str) -> str:
    target = parse_version(target_version)
    targets = json.loads((root / "openspec/release-targets.json").read_text(encoding="utf-8"))
    if targets.get("schema_version") != "kdv.release-targets.v1":
        raise ValueError("unsupported OpenSpec release target schema")
    current = targets.get("current")
    if not isinstance(current, dict):
        raise ValueError("current release target is required")
    minor_line = current.get("minor_line")
    contract = current.get("release_contract")
    if minor_line != f"{target[0]}.{target[1]}":
        raise ValueError(f"{target_version} is outside the declared KDV release line {minor_line}.x")
    if contract != RELEASE_CONTRACT:
        raise ValueError(f"unsupported KDV release contract: {contract}")
    return contract


def manifest_errors(manifest: str) -> list[str]:
    workspace = toml_loads(manifest)
    dependencies = workspace.get("workspace", {}).get("dependencies", {})
    errors: list[str] = []
    for package, (declared_version, _) in REGISTRY_PATCH_MINIMUMS.items():
        if dependency_version(dependencies.get(package)) != declared_version:
            errors.append(f'Cargo.toml must depend on {package} = "{declared_version}".')
    if "v8" in dependencies:
        errors.append("V8 must be supplied only by katana-render-runtime.")
    return errors


def dependency_version(declared: object) -> str | None:
    if isinstance(declared, str):
        return declared
    if not isinstance(declared, dict):
        return None
    if any(key in declared for key in ("path", "git")):
        return None
    version = declared.get("version")
    return version if isinstance(version, str) else None


def selected_engines(dependencies: dict[str, object]) -> dict[str, tuple[str, str]]:
    office2pdf = dependencies.get("office2pdf")
    version = dependency_version(office2pdf)
    if (
        not isinstance(office2pdf, dict)
        or office2pdf.get("package") != "office2pdf"
        or version is None
        or not re.fullmatch(r"=[0-9]+\.[0-9]+\.[0-9]+", version)
    ):
        return {**FIXED_SELECTED_ENGINES, "office2pdf": ("office2pdf", "0.7.0")}
    return {**FIXED_SELECTED_ENGINES, "office2pdf": ("office2pdf", version[1:])}


def compatible_patch(version: object, minimum: tuple[int, int, int]) -> bool:
    if not isinstance(version, str):
        return False
    match = REGISTRY_PATCH_VERSION_RE.fullmatch(version)
    if match is None:
        return False
    parsed = tuple(int(match.group(name)) for name in ("major", "minor", "patch"))
    return parsed[:2] == minimum[:2] and parsed[2] >= minimum[2]


def registry_patch_errors(
    name: str, packages: list[dict[str, object]], declared_version: str, minimum: tuple[int, int, int],
) -> list[str]:
    matches = [package for package in packages if package.get("name") == name]
    if len(matches) != 1:
        return [f"Cargo.lock must contain exactly one {name} package."]
    package = matches[0]
    errors: list[str] = []
    if not compatible_patch(package.get("version"), minimum):
        errors.append(f"{name} must resolve a ^{declared_version}-compatible version from crates.io.")
    if package.get("source") != REGISTRY_SOURCE:
        errors.append(f"{name} must resolve from crates.io, not a path or git override.")
    checksum = package.get("checksum")
    if not isinstance(checksum, str) or not re.fullmatch(r"[0-9a-f]{64}", checksum):
        errors.append(f"{name} crates.io lock entry must include a SHA-256 checksum.")
    return errors


def lockfile_errors(lockfile: str) -> list[str]:
    packages = toml_loads(lockfile).get("package", [])
    errors = [
        error
        for name, (declared_version, minimum) in REGISTRY_PATCH_MINIMUMS.items()
        for error in registry_patch_errors(name, packages, declared_version, minimum)
    ]
    viewers = [entry for entry in packages
               if entry.get("name") == "katana-document-viewer"]
    if any(str(dep).split()[:1] == ["v8"] for viewer in viewers
           for dep in viewer.get("dependencies", [])):
        errors.append("KDV must not depend directly on V8.")
    return errors
