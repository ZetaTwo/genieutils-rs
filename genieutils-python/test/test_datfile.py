from pathlib import Path
from types import SimpleNamespace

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


def test_other_objects_with_the_same_attributes_can_be_saved(decompressed):
    datfile = DatFile.parse(decompressed)
    colours = datfile.player_colours
    fields = [name for name in dir(colours[0]) if not name.startswith("_")]
    colours.append(SimpleNamespace(**{name: getattr(colours[0], name) for name in fields}))
    colours[-1].id = 123

    edited = DatFile.parse(datfile.serialize())

    assert len(edited.player_colours) == len(colours)
    assert edited.player_colours[-1].id == 123


def test_error_names_the_field(decompressed):
    datfile = DatFile.parse(decompressed)
    datfile.techs[22].resource_costs = (1, 2, 3)

    with pytest.raises(TypeError, match="failed to extract field DatFile.techs") as error:
        datfile.serialize()
    assert "Tech.resource_costs" in str(error.value.__cause__)


def test_unsupported_version():
    with pytest.raises(ValueError, match="unsupported dat version"):
        DatFile.parse(b"VER 1.1\0")
