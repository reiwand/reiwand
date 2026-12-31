mod fixture;

use fixture::{DAWN, NOW, Repo};
use reiwand_format::sha256_file;
use reiwand_store::{Fetch, FileFetch, add_repo, install, installed};
use std::cell::Cell;
use std::fs;
use std::io;

struct Count(Cell<usize>);

impl Fetch for Count {
    fn get(&self, base: &str, path: &str, max: u64) -> io::Result<Option<Vec<u8>>> {
        self.0.set(self.0.get() + usize::from(path.starts_with("packages/")));
        FileFetch.get(base, path, max)
    }
}

#[test]
fn reinstalling_a_damaged_version_fetches_it_again_and_a_whole_one_does_not() {
    let repo = Repo::new();
    repo.add(DAWN, "1.0.0");
    repo.publish(NOW);
    let repo_id = add_repo(&repo.data, &FileFetch, &repo.url(), NOW).unwrap().repo_id;
    let spec = format!("{repo_id}/{DAWN}@1.0.0");
    let fetch = Count(Cell::new(0));
    let first = install(&repo.data, &fetch, &spec, NOW, false, false).unwrap();
    assert_eq!(fetch.0.get(), 1);
    assert_eq!(install(&repo.data, &fetch, &spec, NOW, false, false).unwrap(), first);
    assert_eq!(fetch.0.get(), 1, "a whole file is not fetched again");
    let whole = || sha256_file(&first.path).is_ok_and(|h| h == first.sha256);
    let cut = fs::read(&first.path).unwrap();
    fs::write(&first.path, &cut[..cut.len() / 2]).unwrap();
    assert_eq!(install(&repo.data, &fetch, &spec, NOW, false, false).unwrap(), first);
    assert!(fetch.0.get() == 2 && whole(), "a truncated file is repaired");
    fs::remove_file(&first.path).unwrap();
    assert_eq!(install(&repo.data, &fetch, DAWN, NOW, false, false).unwrap(), first);
    assert!(fetch.0.get() == 3 && whole(), "a missing file is repaired");
    assert_eq!(installed(&repo.data).unwrap(), [first]);
}

#[test]
fn a_converted_package_is_whole_while_its_original_is_kept_beside() {
    let repo = Repo::new();
    repo.add(DAWN, "1.0.0");
    repo.publish(NOW);
    let repo_id = add_repo(&repo.data, &FileFetch, &repo.url(), NOW).unwrap().repo_id;
    let spec = format!("{repo_id}/{DAWN}@1.0.0");
    let fetch = Count(Cell::new(0));
    let first = install(&repo.data, &fetch, &spec, NOW, false, false).unwrap();
    let kept = reiwand_format::upgrade::kept(&first.path);
    fs::rename(&first.path, &kept).unwrap();
    fs::write(&first.path, b"the converted copy").unwrap();
    assert_eq!(install(&repo.data, &fetch, &spec, NOW, false, false).unwrap(), first);
    assert_eq!(fetch.0.get(), 1, "the original beside still matches what was listed");
    fs::write(&kept, b"damaged").unwrap();
    assert_eq!(install(&repo.data, &fetch, &spec, NOW, false, false).unwrap(), first);
    assert_eq!(fetch.0.get(), 2, "a damaged original is fetched again");
    reiwand_store::remove(&repo.data, DAWN, None).unwrap();
    assert!(!kept.exists() && !first.path.exists(), "the original leaves with its package");
}
