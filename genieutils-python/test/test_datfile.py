from pathlib import Path

import pytest
from genieutils_rs import DatFile

DATFILE = Path(__file__).parent / "empires2_x2_p1.dat"


@pytest.fixture(scope="module")
def decompressed():
    return DatFile.decompress(DATFILE.read_bytes())


def test_roundtrip(decompressed):
    assert DatFile.parse(decompressed).serialize() == decompressed


def test_edit_survives_roundtrip(decompressed):
    datfile = DatFile.parse(decompressed)
    loom = datfile.techs[22]
    loom.resource_costs[0].amount = 69
    loom.research_locations[0].research_time = 42

    edited = DatFile.parse_compressed(datfile.pack())

    assert edited.techs[22].resource_costs[0].amount == 69
    assert edited.techs[22].research_locations[0].research_time == 42


def test_unsupported_version():
    with pytest.raises(ValueError, match="unsupported dat version"):
        DatFile.parse(b"VER 1.1\0")
