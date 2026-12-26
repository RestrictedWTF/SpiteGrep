import hashlib
import re
import sys
import zipfile
from pathlib import Path


def dig(d):
    return hashlib.sha256(d).hexdigest()


def package(embed, cli, catalog, output):
    native = Path("crates/native")
    items = {
        "include/spitegrep.h": native / "include/spitegrep.h",
        "native.md": native / "README.md",
        "powershell.md": Path("tools/pwsh/README.md"),
        "spitegrep.exe": cli,
        "catalog.exe": catalog,
        "catalog.md": Path("tools/catalog/README.md"),
    }
    for name in [
        "spitegrep_native.dll.lib",
        "spitegrep_native.lib",
        "spitegrep_native.dll",
    ]:
        items[name] = embed / name
    for name in ["SpiteGrep.Binding.dll", "SpiteGrep.psm1", "spitegrep_native.dll"]:
        f = embed / "SpiteGrep" / name
        items["SpiteGrep/" + name] = f
    data = {k: p.read_bytes() for k, p in items.items()}
    if data["spitegrep_native.dll"] != data["SpiteGrep/spitegrep_native.dll"]:
        raise ValueError("PowerShell and native library differ")
    url = "https://github.com/RestrictedWTF/SpiteGrep/blob/development/"
    for key, path in [
        ("catalog.md", Path("tools/catalog")),
        ("native.md", native),
        ("powershell.md", Path("tools/pwsh")),
    ]:

        def resolve(m, path=path):
            href = m.group(1)
            if "://" in href or href.startswith("#") or href == "include/spitegrep.h":
                return m.group()
            new = (path / href).resolve().relative_to(Path.cwd()).as_posix()
            return "](" + url + new + ")"

        data[key] = re.sub(r"\]\(([^)]+)\)", resolve, data[key].decode()).encode()
    data["session.c"] = (
        (native / "README.md")
        .read_text(encoding="utf8")
        .split(chr(96) * 3 + "c\n")[1]
        .split(chr(96) * 3)[0]
        .replace('sg_open("src"', 'sg_open("include"')
        .replace('"TODO|FIXME"', '"sg_session"')
        .encode()
    )
    data["path.c"] = b"""#include "spitegrep.h"
#include <stdio.h>

int main(void) {
    sg_bytes output = {0};
    sg_error error;
    int rc = sg_search_path("include", "SG_SESSION", "*.h", SG_PATH_IGNORE_CASE, 1, &output, &error);
    if (rc == SG_OK && output.len) fwrite(output.data, 1, output.len, stdout);
    if (rc != SG_OK) fprintf(stderr, "%s\\n", error.text);
    sg_bytes_free(&output);
    return rc;
}
"""
    data["README.txt"] = b"""SpiteGrep B31 for Windows x64 v3
Rust 1.100.1 MSVC and PowerShell 7.7. These are unsigned experimental builds.
The command and library are version 0.26 with additive ABI v1 exports.
Use the same PowerShell runtime. From the extracted folder run

.\\spitegrep.exe -in sg_session include
Import-Module ./SpiteGrep
Invoke-SpiteGrep sg_session ./include -Count
$s = Open-SpiteGrep ./include
try { Find-SpiteGrep $s 'sg_session' } finally { Close-SpiteGrep $s }

Compile examples in an x64 MSVC developer shell. Either C file supports both links.
cl /MD /Iinclude session.c spitegrep_native.lib kernel32.lib ntdll.lib userenv.lib ws2_32.lib dbghelp.lib synchronization.lib
cl /MD /Iinclude path.c spitegrep_native.dll.lib
Use the native DLL in the application directory for dynamic linkage.
See native.md and powershell.md for lifetime, output and freshness contracts.
Optional snapshot experiments in catalog.md use catalog.exe.
Archives include private source bytes. Store them outside the source tree.
The SDK makes no automatic use of the experimental archive.
Benchmarks and source at https://github.com/RestrictedWTF/SpiteGrep/tree/development
"""
    data["SHA256SUMS.txt"] = "".join(
        dig(v) + "  " + k + "\n" for k, v in sorted(data.items())
    ).encode()

    output.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(output, "x", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, raw in sorted(data.items()):
            entry = zipfile.ZipInfo(name)
            archive.writestr(entry, raw, compress_type=zipfile.ZIP_DEFLATED)
    with zipfile.ZipFile(output) as archive:
        if set(archive.namelist()) != set(data) or any(
            archive.read(n) != v for n, v in data.items()
        ):
            raise ValueError("package verification failed")
    print(output, len(data), dig(output.read_bytes()))


if __name__ == "__main__":
    package(*map(Path, sys.argv[1:]))
