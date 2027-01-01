//! Typed call to the joint Files and App Store release API.
//! This module only encodes the remote action. The provider must be
//! installed with the matching action in its published schema.

/// A staging folder has exactly one spelling: `/release-name` or
/// `/apps/<primary account>/release-name`. Neither an app's whole storage
/// area nor the published site can be selected. At most 286 bytes.
pub fn release_path(folder: &str) -> Option<Vec<&str>> {
    if folder.len() > 286 {
        return None;
    }
    let path = folder.strip_prefix('/')?;
    let (origin, name) = if let Some(staged) = path.strip_prefix("apps/") {
        let (origin, name) = staged.split_once('/')?;
        if !psibase::is_account_name(origin) {
            return None;
        }
        (Some(origin), name)
    } else {
        if matches!(path, "site" | "apps") {
            return None;
        }
        (None, path)
    };
    if name.len() > 255
        || !matches!(
            name.as_bytes().first(),
            Some(b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_')
        )
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
    {
        return None;
    }
    Some(match origin {
        Some(origin) => vec!["apps", origin, name],
        None => vec![name],
    })
}

#[psibase::service(name = "appstore", dispatch = false)]
#[allow(non_snake_case, unused_variables)]
pub mod service {
    #[action]
    fn release(folder: String, expected: String) {
        unimplemented!()
    }
}
