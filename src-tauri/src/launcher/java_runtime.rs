mod archive;
mod ensure;
mod install;
mod installed;
mod packages;
mod rosetta;
mod strip;
mod vendors;

pub use ensure::{ensure_java_for_launch, ensure_java_for_version_manifest};
pub use install::{install_runtime, install_vendor_runtime, update_vendor_runtime};
pub use installed::{
    BundledJavaRow, installed_checksum, installed_version, list_bundled_runtimes, open_bundled_runtime_folder,
    parse_runtime_key, remove_bundled_runtime, vendor_runtimes,
};
pub use packages::latest_checksum;
pub use rosetta::is_intel_key;
pub use vendors::{JAVA_VENDORS, JavaVendorRow, java_vendors, vendor_name};

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use installed::{parse_runtime_key, runtime_key};
    use rosetta::lacks_arm_natives;

    #[test]
    fn old_lwjgl_has_no_arm_natives() {
        let v = json!({"libraries": [
            {"name": "org.lwjgl:lwjgl:3.2.2", "downloads": {"classifiers": {"natives-macos": {}, "natives-windows": {}}}},
            {"name": "com.mojang:brigadier:1.0.17"}
        ]});
        assert!(lacks_arm_natives(&v));
    }

    #[test]
    fn lwjgl2_has_no_arm_natives() {
        let v = json!({"libraries": [
            {"name": "org.lwjgl.lwjgl:lwjgl-platform:2.9.4-nightly-20150209", "natives": {"osx": "natives-osx"}}
        ]});
        assert!(lacks_arm_natives(&v));
    }

    #[test]
    fn modern_lwjgl_has_arm_natives() {
        let v = json!({"libraries": [
            {"name": "org.lwjgl:lwjgl:3.3.1"},
            {"name": "org.lwjgl:lwjgl:3.3.1:natives-macos"},
            {"name": "org.lwjgl:lwjgl:3.3.1:natives-macos-arm64"}
        ]});
        assert!(!lacks_arm_natives(&v));
    }

    #[test]
    fn no_lwjgl_means_no_intel() {
        let v = json!({"libraries": [{"name": "net.fabricmc:fabric-loader:0.16.0"}]});
        assert!(!lacks_arm_natives(&v));
    }

    #[test]
    fn intel_suffix_parses() {
        assert_eq!(parse_runtime_key("temurin-java8-x64"), Some((Some("temurin"), 8)));
        assert_eq!(parse_runtime_key("zulu-java17"), Some((Some("zulu"), 17)));
        assert_eq!(runtime_key("temurin", 8, true), "temurin-java8-x64");
    }
}
