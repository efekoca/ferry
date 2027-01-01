//! Docker images are pinned by digest, so a run uses exactly the image this build was tested with.
//! `node scripts/update-image-digests.mjs` refreshes the list.

const PINNED: &[(&str, &str)] = &[
    ("composer:2", "sha256:e9b7acaf51666397cca0df2e570b7e1bf01a3bb8154737244025b6e215baaa0e"),
    ("mysql:8.0", "sha256:7dcddc01f13bab2f15cde676d44d01f61fc9f99fe7785e86196dfc07d358ae2b"),
    ("postgres:16", "sha256:8c56a5f8982cf54400049fdfa1887ac6c3894f9a3c2e1c96646a69a7b9751084"),
    ("php:5.6-cli", "sha256:6ce95208609dc66df163ab936c970b3b34cd901b85c747102c5999f08ade9143"),
    ("php:7.0-cli", "sha256:950fa73e35e650ee1d5fff5b053feadcd1dc8c6e83bba07d6c7fd17c44868e22"),
    ("php:7.1-cli", "sha256:e0e6ced092bbf073e4f3e48545a8e1a2592217b3346ef0cb8b18ecacf8ae1522"),
    ("php:7.2-cli", "sha256:42ffbc0798e4449bbd1e14fc4dcb87774aa1ad1900a09ef6a965bc0880aa2161"),
    ("php:7.3-cli", "sha256:bd6f2dc7a4e4537e927355c94a74c3022911aa504278f5f0fd94016c90dfaecc"),
    ("php:7.4-cli", "sha256:620a6b9f4d4feef2210026172570465e9d0c1de79766418d3affd09190a7fda5"),
    ("php:8.0-cli", "sha256:0569e384b9064c04dec55dc6e41be41b494a878dfbb6577a7d76bd50cfd5bc00"),
    ("php:8.1-cli", "sha256:76e563191d1ade120313a8736df24154d21da5155c0756f147c0b01bd19d9087"),
    ("php:8.2-cli", "sha256:c920cf7866c427c21c203fb0e7b1b7996554761bd1c34e5ea646054723df2abb"),
    ("php:8.3-cli", "sha256:19b402dd653a148ab6f93d2d7e001d17dab084563d6236c357539e105947e6be"),
    ("php:8.4-cli", "sha256:d651ca5519da2540f5c7c90488f6e6296a8a768abe6d379a6f53b73d5c413b89"),
    ("php:8.5-cli", "sha256:71fd4f9b2dfdc0d9398a8f5ee2318c71d94cbc5c21c4bb5f74e1d5e38732a807"),
];

/// A tag outside the list stays as it is, so a PHP newer than this build can still be tried.
pub fn pinned(tag: &str) -> String {
    match PINNED.iter().find(|(name, _)| *name == tag) {
        Some((_, digest)) => format!("{tag}@{digest}"),
        None => tag.to_string(),
    }
}

/// The readable name, for reports and messages.
pub fn tag_of(image: &str) -> &str {
    image.split('@').next().unwrap_or(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_image_has_a_full_digest() {
        for (tag, digest) in PINNED {
            let hex = digest.strip_prefix("sha256:").unwrap_or_default();
            assert!(hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()), "{tag}: {digest}");
        }
    }

    #[test]
    fn php_images_are_pinned_and_keep_a_readable_name() {
        let image = pinned("php:8.4-cli");
        assert!(image.starts_with("php:8.4-cli@sha256:"), "{image}");
        assert_eq!(tag_of(&image), "php:8.4-cli");
        assert_eq!(pinned("php:9.9-cli"), "php:9.9-cli");
        assert_eq!(tag_of("ferry-php:8.4-abc"), "ferry-php:8.4-abc");
    }
}
