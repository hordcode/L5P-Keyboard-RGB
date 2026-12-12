use std::{convert::TryInto, path::Path};

use crate::{
    enums::{Brightness, Direction, Effects},
    util::StorageTrait,
};

use error_stack::{Result, ResultExt};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct KeyboardZone {
    pub rgb: [u8; 3],
    pub enabled: bool,
}

impl Default for KeyboardZone {
    fn default() -> Self {
        Self {
            rgb: Default::default(),
            enabled: true,
        }
    }
}

pub type Zones = [KeyboardZone; 4];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: Option<String>,
    pub rgb_zones: Zones,
    // Not present in profiles saved by older versions
    #[serde(default)]
    pub background_zones: Zones,
    pub effect: Effects,
    pub direction: Direction,
    pub speed: u8,
    pub brightness: Brightness,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: None,
            rgb_zones: Zones::default(),
            background_zones: Zones::default(),
            effect: Effects::default(),
            direction: Direction::default(),
            speed: 1,
            brightness: Brightness::default(),
        }
    }
}

#[derive(Debug, Error)]
#[error("Could not load profile")]
pub struct LoadProfileError;

#[derive(Debug, Error)]
#[error("Could not save profile")]
pub struct SaveProfileError;

impl Profile {
    pub fn load_profile(path: &Path) -> Result<Self, LoadProfileError> {
        Self::load(path).change_context(LoadProfileError)
    }

    pub fn save_profile(&mut self, path: &Path) -> Result<(), SaveProfileError> {
        if self.name.is_none() {
            self.name = Some("Untitled".to_string());
        }
        self.save(path).change_context(SaveProfileError)
    }

    pub fn rgb_array(&self) -> [u8; 12] {
        zones_to_arr(&self.rgb_zones)
    }

    pub fn background_rgb_array(&self) -> [u8; 12] {
        zones_to_arr(&self.background_zones)
    }
}

fn zones_to_arr(zones: &Zones) -> [u8; 12] {
    zones.map(|zone| if zone.enabled { zone.rgb } else { [0; 3] }).concat().try_into().unwrap()
}

pub fn arr_to_zones(arr: [u8; 12]) -> Zones {
    [
        KeyboardZone {
            rgb: arr[0..3].try_into().unwrap(),
            enabled: true,
        },
        KeyboardZone {
            rgb: arr[3..6].try_into().unwrap(),
            enabled: true,
        },
        KeyboardZone {
            rgb: arr[6..9].try_into().unwrap(),
            enabled: true,
        },
        KeyboardZone {
            rgb: arr[9..12].try_into().unwrap(),
            enabled: true,
        },
    ]
}

impl StorageTrait<'_> for Profile {}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD_PROFILE: &str = r#"{"name":"Old","rgb_zones":[{"rgb":[255,0,0],"enabled":true},{"rgb":[0,20,60],"enabled":true},{"rgb":[0,20,60],"enabled":true},{"rgb":[0,20,60],"enabled":true}],"effect":"Ripple","direction":"Left","speed":4,"brightness":"Low"}"#;

    #[test]
    fn old_profile_loads_with_black_background() {
        let profile: Profile = serde_json::from_str(OLD_PROFILE).unwrap();

        assert_eq!(profile.rgb_array(), [255, 0, 0, 0, 20, 60, 0, 20, 60, 0, 20, 60]);
        assert_eq!(profile.background_rgb_array(), [0; 12]);
    }

    #[test]
    fn background_survives_a_round_trip() {
        let background = [0, 20, 80, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let profile = Profile {
            background_zones: arr_to_zones(background),
            ..Profile::default()
        };

        let loaded: Profile = serde_json::from_str(&serde_json::to_string(&profile).unwrap()).unwrap();

        assert_eq!(loaded.background_rgb_array(), background);
        assert_eq!(loaded, profile);
    }
}
