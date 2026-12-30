// #![warn(missing_docs)]

pub mod civ;
pub mod common;
pub mod datfile;
pub mod effect;
pub mod graphic;
pub mod playercolour;
pub mod randommaps;
pub mod sound;
pub mod task;
pub mod tech;
pub mod techtree;
pub mod terrainblock;
pub mod terrainrestrictions;
pub mod unit;
pub mod unitheaders;
pub mod versions;

pub use civ::Civ;
pub use common::DebugString;
pub use datfile::DatFile;
pub use effect::{Effect, EffectCommand};
pub use graphic::Graphic;
pub use playercolour::PlayerColour;
pub use randommaps::{MapElevation, MapInfo, MapLand, MapTerrain, MapUnit, RandomMaps};
pub use sound::{Sound, SoundItem};
pub use task::Task;
pub use tech::Tech;
pub use techtree::{
    BuildingConnection, Common, ResearchConnection, TechTree, TechTreeAge, UnitConnection,
};
pub use terrainblock::TerrainBlock;
pub use terrainrestrictions::{TerrainPassGraphic, TerrainRestriction};
pub use unit::Unit;
pub use unitheaders::UnitHeaders;
pub use versions::Version;

#[cfg(test)]
mod tests {
    use super::*;
    use datfile::DatFile;

    #[test]
    fn parse_datfile() {
        let data: Vec<u8> = std::fs::read("test/empires2_x2_p1.dat").unwrap();
        let datfile = DatFile::parse_compressed(&data).unwrap();

        println!("Version: {}", datfile.version);
    }

    #[test]
    fn parse_serialize_datfile() {
        let data: Vec<u8> = std::fs::read("test/empires2_x2_p1.dat").unwrap();

        let inflated = DatFile::decompress(&data).unwrap();
        let datfile = DatFile::parse(&inflated).unwrap();
        let serialized = datfile.serialize().unwrap();

        std::fs::write("test/cmp_inflated.dat", &inflated).unwrap();
        std::fs::write("test/cmp_serialized.dat", &serialized).unwrap();

        assert_eq!(
            inflated, serialized,
            "serialized data not equal to original data"
        );
    }

    #[test]
    fn unit_hotkey_must_match_the_version() {
        use binrw::BinWrite;

        let data: Vec<u8> = std::fs::read("test/empires2_x2_p1.dat").unwrap();
        let datfile = DatFile::parse_compressed(&data).unwrap();
        let version = datfile.version;
        let mut unit = datfile
            .master_players
            .into_iter()
            .flat_map(|civ| civ.master_objects)
            .flatten()
            .next()
            .unwrap();
        let write =
            |unit: &Unit| unit.write_le_args(&mut std::io::Cursor::new(Vec::new()), (version,));
        assert!(write(&unit).is_ok());

        unit.hotkey_id = match unit.hotkey_id {
            Some(_) => None,
            None => Some(16_000),
        };
        assert!(write(&unit).is_err());
    }

    /// Every file from scripts/download_dats.py, skipped if there are none
    #[test]
    fn roundtrip_downloaded_dats() {
        let Ok(dir) = std::fs::read_dir("../dats") else {
            return;
        };
        let paths: Vec<_> = dir
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "dat"))
            .collect();

        let next = std::sync::atomic::AtomicUsize::new(0);
        let failed = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    while let Some(path) =
                        paths.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                    {
                        let data = DatFile::decompress(&std::fs::read(path).unwrap()).unwrap();
                        let serialized = DatFile::parse(&data).and_then(|dat| dat.serialize());
                        if !serialized.is_ok_and(|serialized| serialized == data) {
                            failed.lock().unwrap().push(path);
                        }
                    }
                });
            }
        });
        let failed = failed.into_inner().unwrap();
        assert!(failed.is_empty(), "failed to round-trip: {failed:#?}");
    }
}
