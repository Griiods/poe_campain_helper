//! Reconnaissance du client PoE 2, sans appel Windows.

pub fn is_poe2_client(process_name: &str, exe_path: &str, window_title: &str) -> bool {
    if !is_client_file_name(process_name) {
        return false;
    }
    let path = exe_path.to_ascii_lowercase();
    path.contains("path of exile 2") || window_title == "Path of Exile 2"
}

fn is_client_file_name(process_name: &str) -> bool {
    let name = process_name.to_ascii_lowercase();
    name == "pathofexilesteam.exe"
        || name == "pathofexile.exe"
        || name == "pathofexilesteam"
        || name == "pathofexile"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_client_by_path() {
        assert!(is_poe2_client(
            "PathOfExileSteam.exe",
            r"C:\Jeux\Steam\steamapps\common\Path of Exile 2\PathOfExileSteam.exe",
            "Path of Exile 2",
        ));
    }

    #[test]
    fn standalone_by_title_only() {
        assert!(is_poe2_client("PathOfExile.exe", "", "Path of Exile 2"));
    }

    #[test]
    fn name_without_extension() {
        assert!(is_poe2_client(
            "pathofexilesteam",
            r"D:\Games\Path of Exile 2\bin",
            "",
        ));
    }

    #[test]
    fn poe1_same_exe_name_is_rejected() {
        assert!(!is_poe2_client(
            "PathOfExile.exe",
            r"C:\Program Files (x86)\Grinding Gear Games\Path of Exile\PathOfExile.exe",
            "Path of Exile",
        ));
    }

    #[test]
    fn steam_launcher_stub_is_rejected() {
        assert!(!is_poe2_client(
            "PathOfExile_x64Steam.exe",
            r"C:\Jeux\Steam\steamapps\common\Path of Exile 2\PathOfExile_x64Steam.exe",
            "Path of Exile 2",
        ));
    }

    #[test]
    fn epic_and_korean_names_are_rejected() {
        assert!(!is_poe2_client(
            "PathOfExileEGS.exe",
            r"C:\Epic\Path of Exile 2\PathOfExileEGS.exe",
            "Path of Exile 2",
        ));
        assert!(!is_poe2_client(
            "PathOfExile_KG.exe",
            r"C:\Games\Path of Exile 2\PathOfExile_KG.exe",
            "Path of Exile 2",
        ));
    }
}
