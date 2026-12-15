"""Portable native utilities exposed through the ULTRON Rust bridge."""

from __future__ import annotations

import json
from typing import Any


def xor_checksum(data: bytes | bytearray | memoryview) -> int:
    """Return a non-cryptographic XOR checksum using Rust when available.

    This helper is for lightweight diagnostics and byte-processing comparisons;
    it must never be used for authentication, signatures, or secret validation.
    """
    if not isinstance(data, (bytes, bytearray, memoryview)):
        raise TypeError("data must be bytes, bytearray, or memoryview")
    payload = bytes(data)
    try:
        from openjarvis_rust import ultron_xor_checksum
    except (ImportError, AttributeError):
        result = 0
        for value in payload:
            result ^= value
        return result
    return int(ultron_xor_checksum(payload)) & 0xFF


def native_engine_info() -> dict[str, Any]:
    """Return detected native-backend capabilities without fabricating values."""
    try:
        from openjarvis_rust import ultron_native_engine_info
    except (ImportError, AttributeError):
        return {
            "bridge_available": False,
            "assembly_enabled": False,
            "target_x86_64": None,
            "sse2": None,
            "avx2": None,
        }
    raw = ultron_native_engine_info()
    try:
        result = json.loads(raw)
    except (TypeError, json.JSONDecodeError):
        return {"bridge_available": True, "assembly_enabled": False, "diagnostic_error": "invalid native capability payload"}
    result["bridge_available"] = True
    return result


__all__ = ["native_engine_info", "xor_checksum"]
