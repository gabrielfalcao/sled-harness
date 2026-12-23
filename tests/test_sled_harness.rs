#![allow(unused)]
use iocore::Path;
use sled_harness::{Error, PrimaryHarness, Result, SledHarness};

fn get_test_dir(test_name: &str) -> Result<Path> {
    Ok(dirs::cache_dir()
        .map(|p| Path::from(p))
        .unwrap_or_else(|| Path::new("./.tests").mkdir().unwrap())
        .join("tests")
        .join(test_name))
}

#[test]
fn test_store_retrieve_key_and_remove_key() -> Result<()> {
    let mut harness =
        SledHarness::new(Some(get_test_dir("test_store_retrieve_key_and_remove_key")?))?;
    harness.set_key(b"key1", b"value1")?;
    let value = harness.get_key(b"key1")?;

    assert_eq!(value, b"value1".to_vec());

    harness.remove_key(b"key1")?;

    let value2 = harness.get_key(b"key1");

    assert!(value2.is_err()); // Err(Error::RuntimeError(format!("key not found: key1"))));

    Ok(())
}

#[test]
fn test_get_map() -> Result<()> {
    let mut harness = SledHarness::new(Some(get_test_dir("test_get_map")?))?;
    harness.set_key(b"key1", b"value1")?;
    harness.set_key(b"chave2", b"valor2")?;
    harness.set_key(b"key3", b"value3")?;

    let result = harness.get_map()?;

    assert_eq!(result.len(), 3);
    assert_eq!(result.get(&(b"key1".to_vec())).unwrap(), &b"value1".to_vec());
    assert_eq!(result.get(&(b"chave2".to_vec())).unwrap(), &b"valor2".to_vec());
    assert_eq!(result.get(&(b"key3".to_vec())).unwrap(), &b"value3".to_vec());


    Ok(())
}

#[test]
fn test_len() -> Result<()> {
    let mut harness = SledHarness::new(Some(get_test_dir("test_len")?))?;
    harness.set_key(b"key1", b"value1")?;
    harness.set_key(b"chave2", b"valor2")?;
    harness.set_key(b"key3", b"value3")?;

    let result = harness.len()?;
    assert_eq!(result, 3);
    assert_eq!(harness.is_empty()?, false);

    Ok(())
}
