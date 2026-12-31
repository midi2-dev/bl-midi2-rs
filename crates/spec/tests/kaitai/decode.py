"""Decodes test vectors with the Python parser Kaitai generates from ksy/.

Usage: kaitai-struct-compiler -t python --outdir OUT ksy/ump.ksy
       python3 tests/kaitai/decode.py OUT

The vectors and expected values come from the midi2 crate's unit tests and
the spec's figures. Exits non-zero on any mismatch.
"""

import struct
import sys

sys.path.insert(0, sys.argv[1])
from ump import Ump  # noqa: E402

failures = 0

def decode(words):
    return [p.message.message for p in Ump.from_bytes(struct.pack(f">{len(words)}I", *words)).packets]

def check(name, got, want):
    global failures
    status = "ok" if got == want else "MISMATCH"
    failures += got != want
    print(f"{status:9} {name}: {got!r} (want {want!r})")

m = decode([0x4898_5E03, 0x6A14_E98A])[0]  # MIDI 2.0 note on with a pitch 7.9 attribute
check("cv2 note on type", type(m).__name__, "NoteOn")
check("cv2 note number", m.note_number, 0x5E)
check("cv2 velocity", m.velocity, 0x6A14)
check("cv2 attribute type", int(m.attribute_type), 3)

m = decode([0xD010_0006, 0xF207_0000, 0x0000_0000, 0x8000_0000])[0]  # B flat minor, M2-104-UM Figure 76
check("chord tonic", (int(m.tonic_sharps_flats), int(m.tonic), int(m.chord_type)), (0xF, 2, 7))
check("chord bass", int(m.bass_sharps_flats), 8)

m = decode([0x1AF2_7D6C])[0]
check("spp position", m.position, 0x367D)

m = decode([0xF002_0000, 0x000f_3328, 0x4A1E_1870, 0x4354_3201])[0]
check("device manufacturer", m.device_manufacturer, [0x0F, 0x33, 0x28])
check("device family", m.device_family, 0xF4A)
check("device model", m.device_family_model_number, 0x3818)
check("software version", m.software_version, [0x43, 0x54, 0x32, 0x1])

m = decode([0xF011_9136, 0x0D08_0120, 0x0, 0x0])[0]
check("fb info", (m.active, m.function_block_number, m.first_group, m.number_of_groups_spanned), (True, 0x11, 0xD, 0x8))

ms = decode([0xD050_0106, 0x4769_6D6D, 0x6520_736F, 0x6D65_2073, 0xD0D0_0106, 0x6967_6E61, 0x6C21_0000, 0x0000_0000])
check("lyricist text", "".join(p.text for p in ms), "Gimme some signal!")

m = decode([0x3016_0102, 0x0304_0506])[0]
check("sysex7", (int(m.status), m.number_of_bytes, m.data), (1, 6, bytes([1, 2, 3, 4, 5, 6])))

m = decode([0x541E_BB00, 0x0102_0304, 0x0506_0708, 0x090A_0B0C])[0]
check("sysex8", (int(m.status), m.number_of_bytes, m.stream_id, m.data), (1, 14, 0xBB, bytes(range(13))))

m = decode([0x543F_BB00, 0x0, 0x0, 0x0])[0]  # an unexpected end, M2-104-UM §7.8.1
check("sysex8 unexpected end", (int(m.status), m.number_of_bytes, m.stream_id), (3, 0xF, 0xBB))

m = decode([0x0020_1234])[0]
check("utility timestamp", m.time_data, 0x1234)

m = decode([0x40C0_0001, 0x7500_7F00])[0]
check("cv2 program change bank", (m.program, m.bank_valid, m.bank), (0x75, True, 0x7F << 7))

sys.exit(1 if failures else 0)
