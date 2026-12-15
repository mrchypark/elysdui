use std::path::{Component, Path};

pub fn asset_key<'a>(path: &'a str, materialized_root: &Path) -> Option<&'a str> {
    let key = if let Some(key) = path.strip_prefix("/assets/").or_else(|| path.strip_prefix("assets/")) {
        key
    } else if Path::new(path).is_absolute() {
        Path::new(path).strip_prefix(materialized_root).ok()?.to_str()?
    } else {
        path
    };
    (!key.is_empty() && Path::new(key).components().all(|part| matches!(part, Component::Normal(_))))
        .then_some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_and_materialized_paths_resolve_to_the_same_bundled_image() {
        let root = Path::new("/private/sdui/Documents/catalogue-assets");
        for path in ["sample.svg", "/assets/sample.svg", "assets/sample.svg", "/private/sdui/Documents/catalogue-assets/sample.svg"] {
            assert_eq!(asset_key(path, root), Some("sample.svg"));
        }
        assert_eq!(asset_key("/private/sdui/Documents/catalogue-assets/ely/native-architecture.svg", root), Some("ely/native-architecture.svg"));
    }

    #[test]
    fn unrelated_files_and_parent_paths_are_not_bundled_assets() {
        let root = Path::new("/private/sdui/Documents/catalogue-assets");
        for path in ["/private/photo.png", "/private/sdui/Documents/catalogue-assets-copy/sample.svg", "/private/sdui/Documents/catalogue-assets/../photo.png", "/assets/../photo.png"] {
            assert_eq!(asset_key(path, root), None);
        }
    }
}
