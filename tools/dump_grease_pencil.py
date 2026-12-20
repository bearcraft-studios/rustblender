# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""What Blender makes of a file's grease pencil: every attribute of its layers and drawings.

    blender -b --factory-startup FILE.blend --python dump_grease_pencil.py -- OUT.txt [NAME]

One line for each attribute, of the grease pencil NAME or of all:
    ID LAYER_INDEX FRAME ATTRIBUTE DOMAIN TYPE VALUES...
(layer index and frame are "-" for an attribute of the layers). The fixture of the test
`old_grease_pencil_becomes_the_new_kind` (crates/blenloader/tests/open_versions.rs) is made with it.
"""

import sys

import bpy

FIELDS = {"FLOAT_VECTOR": "vector", "FLOAT2": "vector", "FLOAT_COLOR": "color"}


def lines(head, attributes):
    for a in attributes:
        field = FIELDS.get(a.data_type, "value")
        values = []
        for item in a.data:
            v = getattr(item, field)
            values.extend(v if field != "value" else (v,))
        yield " ".join([*head, a.name, a.domain, a.data_type, *("%.9g" % float(v) for v in values)])


args = sys.argv[sys.argv.index("--") + 1:]
out = []
for gp in bpy.data.grease_pencils:
    if len(args) > 1 and gp.name != args[1]:
        continue
    out.extend(lines([gp.name, "-", "-"], gp.attributes))
    for i, layer in enumerate(gp.layers):
        for frame in layer.frames:
            out.extend(lines([gp.name, str(i), str(frame.frame_number)], frame.drawing.attributes))
with open(args[0], "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(out) + "\n")
