# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Calling a headless Blender's own functions from its Python (Windows only).

In background mode Blender never lays out its screens (`screen_refresh_if_needed` in
editors/screen/screen_edit.cc returns early), so `bpy` only reports the rectangles the file was
saved with. This module finds the functions that do the layout in the symbol file Blender ships
(`blender.pdb`) and calls them with ctypes, so the original itself works out the geometry without
ever opening a window. It also reads and writes DNA structs in memory, with the offsets our
generated `crates/dna` carries.

Only functions with external linkage are listed in the symbol file.
"""

import ctypes
import os
import re
import struct

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))


def pdb_publics(path):
    """The public symbols of a PDB: {decorated name: (section, offset)}."""
    with open(path, "rb") as f:
        d = f.read()
    block, _, _, dir_len, _, map_addr = struct.unpack_from("<6I", d, 32)

    def count(n):
        return (n + block - 1) // block

    n = count(dir_len)
    dir_blocks = struct.unpack_from("<%dI" % n, d, map_addr * block)
    directory = b"".join(d[b * block:b * block + block] for b in dir_blocks)[:dir_len]
    streams = struct.unpack_from("<I", directory)[0]
    sizes = struct.unpack_from("<%dI" % streams, directory, 4)
    at = 4 + 4 * streams
    table = []
    for s in sizes:
        s = 0 if s == 0xFFFFFFFF else s
        k = count(s)
        table.append((s, struct.unpack_from("<%dI" % k, directory, at)))
        at += 4 * k

    def stream(i):
        size, blocks = table[i]
        return b"".join(d[b * block:b * block + block] for b in blocks)[:size]

    records = stream(struct.unpack_from("<H", stream(3), 20)[0])
    out = {}
    at = 0
    while at + 4 <= len(records):
        length, kind = struct.unpack_from("<HH", records, at)
        if kind == 0x110E:  # S_PUB32
            offset, section = struct.unpack_from("<IH", records, at + 8)
            end = records.index(b"\0", at + 14)
            out[records[at + 14:end].decode("ascii", "replace")] = (section, offset)
        at += length + 2
    return out


def pdb_module_procs(path, module_part):
    """The procedures (S_GPROC32, S_LPROC32) of the modules whose name has `module_part`: {name: (section,
    offset)}. Static functions are only here, not among the publics."""
    with open(path, "rb") as f:
        d = f.read()
    block, _, _, dir_len, _, map_addr = struct.unpack_from("<6I", d, 32)

    def count(n):
        return (n + block - 1) // block

    n = count(dir_len)
    dir_blocks = struct.unpack_from("<%dI" % n, d, map_addr * block)
    directory = b"".join(d[b * block:b * block + block] for b in dir_blocks)[:dir_len]
    streams = struct.unpack_from("<I", directory)[0]
    sizes = struct.unpack_from("<%dI" % streams, directory, 4)
    at = 4 + 4 * streams
    table = []
    for s in sizes:
        s = 0 if s == 0xFFFFFFFF else s
        k = count(s)
        table.append((s, struct.unpack_from("<%dI" % k, directory, at)))
        at += 4 * k

    def stream(i):
        size, blocks = table[i]
        return b"".join(d[b * block:b * block + block] for b in blocks)[:size]

    dbi = stream(3)
    mod_info_size = struct.unpack_from("<i", dbi, 24)[0]
    mods, at, out = dbi[64:64 + mod_info_size], 0, {}
    while at + 64 <= len(mods):
        sym_stream, sym_bytes = struct.unpack_from("<HI", mods, at + 34)
        name_at = at + 64
        name_end = mods.index(b"\0", name_at)
        obj_end = mods.index(b"\0", name_end + 1)
        module = mods[name_at:name_end].decode("ascii", "replace")
        at = (obj_end + 1 + 3) & ~3
        if module_part not in module.replace("\\", "/") or sym_stream == 0xFFFF:
            continue
        syms = stream(sym_stream)[4:sym_bytes]
        pos = 0
        while pos + 4 <= len(syms):
            length, kind = struct.unpack_from("<HH", syms, pos)
            if kind in (0x1110, 0x110F):
                offset, section = struct.unpack_from("<IH", syms, pos + 32)
                end = syms.index(b"\0", pos + 39)
                out.setdefault(syms[pos + 39:end].decode("ascii", "replace"), (section, offset))
            pos += length + 2
    return out


def exe_sections(path):
    with open(path, "rb") as f:
        d = f.read(16384)
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    n = struct.unpack_from("<H", d, pe + 6)[0]
    opt = struct.unpack_from("<H", d, pe + 20)[0]
    return [struct.unpack_from("<I", d, pe + 24 + opt + 40 * i + 12)[0] for i in range(n)]


class Internals:
    """The functions of the running Blender by name."""

    def __init__(self):
        exe = bpy.app.binary_path
        publics = pdb_publics(os.path.join(os.path.dirname(exe), "blender.pdb"))
        sections = exe_sections(exe)
        k32 = ctypes.WinDLL("kernel32")
        k32.GetModuleHandleW.restype = ctypes.c_void_p
        base = k32.GetModuleHandleW(None)
        self.address = {}
        for name, (section, offset) in publics.items():
            # `?name@inner@outer@blender@@...` is "outer::inner::name" here.
            m = re.match(r"\?(\w+)@((?:\w+@)*)blender@@", name)
            if m and 0 < section <= len(sections):
                path = m.group(2).split("@")[-2::-1] + [m.group(1)] if m.group(2) else [m.group(1)]
                self.address.setdefault("::".join(path), base + sections[section - 1] + offset)
        # `U` is the preferences: a check that the addresses belong to this very program.
        if self.address.get("U") != bpy.context.preferences.as_pointer():
            raise SystemExit("blender.pdb does not belong to this blender.exe")

    def function(self, name, restype, *argtypes):
        return ctypes.CFUNCTYPE(restype, *argtypes)(self.address[name])

    def static_function(self, module_part, name, restype, *argtypes):
        """A function that is `static` in the file of a module whose name has `module_part`."""
        exe = bpy.app.binary_path
        procs = pdb_module_procs(os.path.join(os.path.dirname(exe), "blender.pdb"), module_part)
        section, offset = procs[name]
        k32 = ctypes.WinDLL("kernel32")
        k32.GetModuleHandleW.restype = ctypes.c_void_p
        base = k32.GetModuleHandleW(None)
        return ctypes.CFUNCTYPE(restype, *argtypes)(base + exe_sections(exe)[section - 1] + offset)


FORMATS = {"i8": "b", "u8": "B", "i16": "h", "u16": "H", "i32": "i", "u32": "I", "f32": "f", "Ptr": "Q",
           "rcti": "4i", "rctf": "4f", "vec2s": "2h", "[f32; 2]": "2f", "ListBase": "2Q", "[u8; 64]": "64s"}


class Dna:
    """Members of DNA structs in memory, by the names of crates/dna."""

    def __init__(self, *structs):
        with open(os.path.join(HERE, "..", "crates", "dna", "src", "generated.rs"), encoding="utf-8") as f:
            src = f.read()
        self.members = {}
        for s in structs:
            body = re.search(r"pub struct %s \{(.*?)\n\}" % s, src, re.S).group(1)
            types = dict(re.findall(r"pub (?:r#)?(\w+): (.+),", body))
            offsets = re.findall(r"offset_of!\(%s, (?:r#)?(\w+)\) == (\d+)" % s, src)
            self.members[s] = {m: (int(o), FORMATS.get(types.get(m))) for m, o in offsets}

    def get(self, s, address, member):
        offset, fmt = self.members[s][member]
        v = struct.unpack(fmt, ctypes.string_at(address + offset, struct.calcsize(fmt)))
        return v[0] if len(v) == 1 else v

    def set(self, s, address, member, *values):
        offset, fmt = self.members[s][member]
        data = struct.pack(fmt, *values)
        ctypes.memmove(address + offset, data, len(data))

    def list(self, s, address, member):
        """The addresses of a ListBase's items (every DNA list item starts with `next`)."""
        at = self.get(s, address, member)[0]
        out = []
        while at:
            out.append(at)
            at = struct.unpack("Q", ctypes.string_at(at, 8))[0]
        return out
