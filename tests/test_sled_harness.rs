#![allow(unused)]
use iocore::Path;
use sled_harness::{Error, PrimaryHarness, Result, SledHarness};

fn get_test_dir() -> Result<Path> {
    Ok(dirs::cache_dir()
        .map(|p| Path::from(p))
        .unwrap_or_else(|| Path::new("./.tests").mkdir().unwrap())
        .join("tests"))
}

#[test]
fn test_store_retrieve_key_and_remove_key() -> Result<()> {
    let mut harness = SledHarness::new(Some(get_test_dir()?))?;
    harness.set_key(b"key1", b"value1")?;
    let value = harness.get_key(b"key1")?;

    assert_eq!(value, b"value1".to_vec());

    harness.remove_key(b"key1")?;

    let value2 = harness.get_key(b"key1");

    assert!(value2.is_err()); // Err(Error::RuntimeError(format!("key not found: key1"))));

    Ok(())
}
