//! Files the operator puts beside the API, read when it starts: the brand's
//! images (ADR-222), the skill packs (ADR-234). Each is read within its
//! weight, and only once known to be a file.

use std::fs;
use std::io::Read;
use std::path::Path;

/// The file's bytes, one more than `most` at most: never a huge file read
/// whole to be refused. What it is, read before it is opened: a named pipe
/// would hold the start forever. Why it is not read, in French.
pub fn read_within(path: &Path, most: u64) -> Result<Vec<u8>, String> {
    let kind = fs::metadata(path).map_err(|error| format!("illisible ({error})"))?;
    if !kind.is_file() {
        return Err("ce n’est pas un fichier".into());
    }
    let file = fs::File::open(path).map_err(|error| format!("illisible ({error})"))?;
    let mut bytes = Vec::new();
    file.take(most + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("illisible ({error})"))?;
    Ok(bytes)
}

/// The names a folder holds, hidden ones (`.DS_Store`…) left alone, in
/// order: one more than `most` at most, the listing stopped there, never a
/// huge folder read whole to be refused. Why it is not read, in French.
pub fn visible_names(folder: &Path, most: usize) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(folder).map_err(|error| format!("illisible ({error})"))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("illisible ({error})"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') {
            names.push(name);
            if names.len() > most {
                break;
            }
        }
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listing_stops_one_name_past_its_bound() {
        let path = std::env::temp_dir().join(format!("mimorya-names-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        for name in ["e", "c", "a", "d", "b", ".cache"] {
            fs::write(path.join(name), b"").unwrap();
        }
        let few = visible_names(&path, 2).unwrap();
        let all = visible_names(&path, 10).unwrap();
        let _ = fs::remove_dir_all(&path);
        assert_eq!(few.len(), 3, "{few:?}");
        assert!(few.iter().all(|name| !name.starts_with('.')), "{few:?}");
        assert_eq!(all, ["a", "b", "c", "d", "e"]);
    }
}
