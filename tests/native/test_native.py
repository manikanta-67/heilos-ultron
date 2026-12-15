from __future__ import annotations

import pytest

from openjarvis.native import native_engine_info, xor_checksum


def test_xor_checksum_matches_python_reference() -> None:
    for payload in (b"", b"ULTRON", bytes(range(256)), b"x" * 4099):
        expected = 0
        for value in payload:
            expected ^= value
        assert xor_checksum(payload) == expected


def test_xor_checksum_rejects_non_bytes() -> None:
    with pytest.raises(TypeError):
        xor_checksum("not bytes")  # type: ignore[arg-type]


def test_native_engine_info_is_well_formed() -> None:
    info = native_engine_info()
    assert isinstance(info, dict)
    assert "assembly_enabled" in info
    assert "bridge_available" in info
