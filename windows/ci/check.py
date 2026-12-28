"""Vigil sees every notification, so it must have no way to tell anyone. This stops the build if a library appears, if any
code could open a connection, or if the finished program would ask Windows for anything that could.

python check.py [Vigil.exe ...]"""
import re, struct, sys
from pathlib import Path
here = Path(__file__).resolve().parent.parent; wrong = []

# What it's made of: Microsoft's description of Windows, and a small unpacker for WebP pictures. The last four only help to build it.
ALLOWED = {"vigil", "image-webp", "byteorder-lite", "quick-error", "windows", "windows-collections", "windows-core", "windows-future", "windows-implement", "windows-interface",
           "windows-link", "windows-numerics", "windows-result", "windows-strings", "windows-threading", "proc-macro2", "quote", "syn", "unicode-ident"}
wrong += [f"a library that isn't allowed: {n}" for n in sorted(set(re.findall(r'^name = "(.+)"', (here / "Cargo.lock").read_text(), re.M)) - ALLOWED)]

ways = re.compile(r"std::net|TcpStream|UdpSocket|WinSock|WinInet|WinHttp|Networking|Windows::Web|Win32_NetworkManagement|URLDownload|InternetOpen|https?://", re.I)
for f in [*here.glob("src/**/*"), here / "Cargo.toml", here / "build.rs"]:
    if f.is_file(): wrong += [f"{f.name}:{i}: {l.strip()}" for i, l in enumerate(f.read_text(encoding="utf-8").splitlines(), 1) if ways.search(l)]
# The only thing that it ever opens is a page of Windows' own settings.
for f in here.glob("src/*.rs"):
    for l in f.read_text(encoding="utf-8").splitlines():
        if re.search(r"ShellExecute\w*\(|Command::new", l) and "ms-settings:" not in l: wrong.append(f"{f.name} opens something else: {l.strip()}")

def imports(path):
    """The names of every part of Windows that a program uses, whether from the start or only later."""
    b = path.read_bytes(); u = lambda f, a: struct.unpack_from("<" + f, b, a); pe = u("I", 60)[0]; assert b[pe:pe + 4] == b"PE\0\0"
    machine, n = u("HH", pe + 4); size = u("H", pe + 20)[0]; opt = pe + 24; assert u("H", opt)[0] == 0x20B
    sections = [u("IIII", opt + size + i * 40 + 8) for i in range(n)]
    def at(rva):
        for vs, va, rs, raw in sections:
            if va <= rva < va + max(vs, rs): return raw + rva - va
        raise ValueError(hex(rva))
    text = lambda rva: b[at(rva):b.index(b"\0", at(rva))].decode().lower(); names = set()
    for index, step, name in ((1, 20, 12), (13, 32, 4)):
        rva = u("I", opt + 112 + index * 8)[0]
        while rva and (r := u("I", at(rva) + name)[0]): names.add(text(r)); rva += step
    return {0xAA64: "ARM64", 0x8664: "x64"}.get(machine, hex(machine)), sorted(names)

NETWORK = re.compile(r"ws2_32|wsock32|mswsock|wininet|winhttp|webio|urlmon|dnsapi|iphlpapi|websocket|httpapi|rasapi|netapi|mpr\.dll|bits|webview|winscard|fwpuclnt")
for exe in map(Path, sys.argv[1:]):
    kind, names = imports(exe); print(f"{exe} is for {kind} and uses:", ", ".join(names)); wrong += [f"{exe.name} could go online with {n}" for n in names if NETWORK.search(n)]
if wrong: print("\n".join("NOT ALLOWED  " + w for w in wrong)); sys.exit(1)
print("Nothing in it can go online, and nothing unexpected is in it.")
