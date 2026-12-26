pub mod config;
pub mod importer;
pub mod manifest;
mod media;
pub mod reports;
pub mod resources;
pub mod self_update;
pub mod updater;

pub const OLD_MANIFEST: &str = "https://shadow-test.zaikinagroup.ru/updates/manifest-v1.json";
pub const LEGACY_MANIFEST: &str =
    "https://shadow-test.zaikinagroup.ru/updates/manifest-legacy-v1.json";
pub const OLD_STABLE_MANIFEST: &str =
    "https://shadow-test.zaikinagroup.ru/updates/manifest-stable-v1.json";
pub const PROD_MANIFEST: &str = "https://shadow-test.zaikinagroup.ru/updates/manifest-prod-v1.json";
pub const TEST_MANIFEST: &str = "https://shadow-test.zaikinagroup.ru/updates/manifest-test-v1.json";
pub const DEFAULT_MANIFEST: &str = TEST_MANIFEST;
pub const NEW_GAME_MANIFEST: &str =
    "https://shadow-test.zaikinagroup.ru/updates/manifest-new-game-v1.json";

pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}
