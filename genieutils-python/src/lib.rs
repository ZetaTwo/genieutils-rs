use pyo3::prelude::*;

#[pymodule]
mod genieutils_rs {
    #[pymodule_export]
    use genieutils::civ::python::PyRgeMasterPlayer;
    #[pymodule_export]
    use genieutils::datfile::python::PyDatFile;
    #[pymodule_export]
    use genieutils::effect::python::{PyRgeEffect, PyRgeEffectCommand};
    #[pymodule_export]
    use genieutils::graphic::python::{PyRgePictureList, PyRgeSoundList, PyRgeSprite};
    #[pymodule_export]
    use genieutils::playercolour::python::PyRgeColorTable;
    #[pymodule_export]
    use genieutils::randommaps::python::{
        PyRgeElevationDataEntry, PyRgeLandDataEntry, PyRgeMapData, PyRgeMapDataEntry,
        PyRgeObjectDataEntry, PyRgeTerrainDataEntry,
    };
    #[pymodule_export]
    use genieutils::sound::python::{PyRgeSound, PyRgeSoundInfo};
    #[pymodule_export]
    use genieutils::task::python::PyRgeTask;
    #[pymodule_export]
    use genieutils::tech::python::{PyResearchLocation, PyTechAttributeCost, PyTechTree};
    #[pymodule_export]
    use genieutils::techtree::python::{
        PyTribeAges, PyTribeBuildings, PyTribePreregs, PyTribeTechTree, PyTribeTechnologies,
        PyTribeUnits,
    };
    #[pymodule_export]
    use genieutils::terrainblock::python::{PyRgeMap, PyRgeTileSet, PyRgeTileSize, PyRgeTobPicts};
    #[pymodule_export]
    use genieutils::terrainrestrictions::python::{PyRgeExtraTerrainTable, PyTerrainRestriction};
    #[pymodule_export]
    use genieutils::unit::python::{
        PyAttributeCost, PyAttributeHeld, PyBuildingAnnex, PyRgeArmorWeaponInfo,
        PyRgeDamageSpriteInfo, PyRgeMasterActionObject, PyRgeMasterCombatObject,
        PyRgeMasterMissileObject, PyRgeMasterMovingObject, PyRgeMasterStaticObject,
        PyTrainLocation, PyTribeMasterBuildingObject, PyTribeMasterCombatObject,
    };
    #[pymodule_export]
    use genieutils::unitheaders::python::{PyRgeTaskList, PyUnitHeaders};
    #[pymodule_export]
    use genieutils::Version;
}
