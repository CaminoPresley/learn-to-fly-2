//! Serves the files under `rust-port/assets/` from inside the binary.
//! Load them as `embedded://art/player/penguin.png`.
use bevy::{asset::io::embedded::EmbeddedAssetRegistry, prelude::*};
use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

pub struct EmbeddedAssetsPlugin;

impl Plugin for EmbeddedAssetsPlugin {
    fn build(&self, app: &mut App) {
        let registry = app.world_mut().resource_mut::<EmbeddedAssetRegistry>();
        for (name, bytes) in ASSETS {
            registry.insert_asset(PathBuf::new(), Path::new(name), *bytes);
        }
    }
}
