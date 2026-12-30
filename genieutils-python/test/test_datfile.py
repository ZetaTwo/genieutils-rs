from pathlib import Path

import pytest
from genieutils_rs import DatFile, RgeEffect, RgeEffectCommand

DATFILE = Path(__file__).parent / "empires2_x2_p1.dat"


@pytest.fixture(scope="module")
def decompressed():
    return DatFile.decompress(DATFILE.read_bytes())


def test_roundtrip(decompressed):
    assert DatFile.parse(decompressed).serialize() == decompressed


def test_edit_survives_roundtrip(decompressed):
    datfile = DatFile.parse(decompressed)
    loom = datfile.tech_tree[22]
    loom.attribute_cost[0].amount = 69
    loom.research_locations[0].research = 42

    edited = DatFile.parse_compressed(datfile.pack())

    assert edited.tech_tree[22].attribute_cost[0].amount == 69
    assert edited.tech_tree[22].research_locations[0].research == 42


def test_tech_tree_lists_can_be_edited_in_place(decompressed):
    def lists(tree):
        for group in (tree.tech_tree_ages, tree.tech_tree_buildings, tree.tech_tree_units, tree.tech_tree_techs):
            for name in dir(group[0]):
                if name.startswith("dependent_"):
                    yield getattr(group[0], name)

    datfile = DatFile.parse(decompressed)
    for values in lists(datfile.tech_tree_help):
        values.append(5)

    edited = list(lists(DatFile.parse(datfile.serialize()).tech_tree_help))

    assert len(edited) == 10
    assert all(values[-1] == 5 for values in edited)


def test_damage_percent_is_a_percentage(decompressed):
    datfile = DatFile.parse(decompressed)
    units = [unit for civ in datfile.master_players for unit in civ.master_objects if unit]

    assert {graphic.damage_percent for unit in units for graphic in unit.damage_sprites} == {25, 33, 50, 66, 75}


def test_byte_lists_can_be_edited_in_place(decompressed):
    datfile = DatFile.parse(decompressed)
    datfile.map.terrain_types[0].obj_placement_flag[-1] = 7

    assert DatFile.parse(datfile.serialize()).map.terrain_types[0].obj_placement_flag[-1] == 7


def test_new_objects_can_be_saved(decompressed):
    datfile = DatFile.parse(decompressed)
    command = RgeEffectCommand(command=4, change_num1=83, change_num2=-1, change_num3=0, change_amount=15.0)
    datfile.effects.append(RgeEffect(name="More villager HP", effect_list=[command]))

    effect = DatFile.parse(datfile.serialize()).effects[-1]

    assert effect.name == "More villager HP"
    assert len(effect.effect_list) == 1
    assert effect.effect_list[0].change_num1 == 83
    assert effect.effect_list[0].change_amount == 15.0


def test_error_names_the_field(decompressed):
    datfile = DatFile.parse(decompressed)
    datfile.tech_tree[22].attribute_cost = (1, 2, 3)

    with pytest.raises(TypeError, match="failed to extract field DatFile.tech_tree") as error:
        datfile.serialize()
    assert "TechTree.attribute_cost" in str(error.value.__cause__)


def test_unsupported_version():
    with pytest.raises(ValueError, match="unsupported dat version"):
        DatFile.parse(b"VER 1.1\0")
