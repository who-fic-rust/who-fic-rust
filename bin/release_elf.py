"""Check Linux release headers without running the packaged executable."""

import struct


DEBIAN_TARGETS = {"amd64": "x86_64-unknown-linux-musl", "arm64": "aarch64-unknown-linux-musl"}
ELF_MACHINES = {"x86_64-unknown-linux-musl": 62, "aarch64-unknown-linux-musl": 183}
ELF_HEADER_SIZE = 64


def check_elf(target, data):
    # ELFCLASS64, ELFDATA2LSB, EV_CURRENT. Static PIE uses ET_DYN.
    if len(data) < ELF_HEADER_SIZE or data[:7] != b"\x7fELF\x02\x01\x01":
        raise ValueError(f"expected a little-endian ELF64 header for {target}")
    kind, machine = struct.unpack_from("<HH", data, 16)
    if kind not in (2, 3) or machine != ELF_MACHINES[target]:
        raise ValueError(f"ELF type {kind} or machine {machine} does not match {target}")
