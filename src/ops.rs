use std::{collections::HashMap, io::Read, sync::LazyLock};

use iocore::Path;
use sanitation::SString;

use crate::{Error, Result, sled};
pub const DEFAULT_SUBPATH: &'static str = "core";
pub trait PrimaryHarness<'k> {
    fn set_db_path(&mut self, database_path: Option<String>) -> Result<()>;
    fn get_db_path(&self) -> Result<Path>;
    fn db(&mut self) -> Result<&crate::sled::Db>;
    fn set_key(&mut self, key: &'k [u8], value: &'k [u8]) -> Result<()> {
        let tree = self.db()?;
        let skey = SString::new(key)
            .safe()
            .map_err(|e| Error::DatabaseError(format!("key is not a valid string")))?;
        tree.insert(key.to_vec(), value.to_vec())?;
        tree.flush()?;
        Ok(())
    }
    fn get_key(&mut self, key: &'k [u8]) -> Result<Vec<u8>> {
        let tree = self.db()?;
        match tree.get(key)?.map(|i| i.to_vec()) {
            Some(value) => Ok(value),
            None => Err(Error::RuntimeError(format!(
                "key not found: {key}",
                key = SString::new(key).safe().unwrap_or_else(|_| hex::encode(key))
            ))),
        }
    }
    fn remove_key(&mut self, key: &[u8]) -> Result<()> {
        let tree = self.db()?;
        tree.remove(key)?;
        tree.flush()?;
        Ok(())
    }
    fn get_map(&mut self) -> Result<HashMap<Vec<u8>, Vec<u8>>> {
        let db = self.db()?;
        let mut result = HashMap::<Vec<u8>, Vec<u8>>::new();
        for (key, value) in db
            .iter()
            .filter(|r| r.is_ok())
            .map(|r| r.unwrap())
            .map(|(key, value)| (key.to_vec(), value.to_vec()))
        {
            result.insert(key, value);
        }
        Ok(result)
    }
    fn list_keys(&mut self) -> Result<Vec<Vec<u8>>> {
        let db = self.db()?;
        let mut result = Vec::<Vec<u8>>::new();
        for key in db.iter().filter(|r| r.is_ok()).map(|r| r.unwrap()).map(|(key, _)| key.to_vec())
        {
            result.push(key);
        }
        Ok(result)
    }
    fn len(&mut self) -> Result<usize> {
        let db = self.db()?;
        Ok(db.iter().filter(|r| r.is_ok()).map(|r| r.unwrap()).map(|(_, _)| 1).count())
    }
    fn is_empty(&mut self) -> Result<bool> {
        Ok(self.len()? == 0)
    }
}

pub struct SledHarness {
    database_path: Path,
    tree: crate::sled::Db,
}

impl SledHarness {
    pub fn new(database_path: Option<Path>) -> Result<SledHarness> {
        let path = match dirs::data_local_dir().map(|p| Path::from(p)) {
            Some(path) => path,
            None => return Err(Error::RuntimeError(format!("failed to get data local dir"))),
        };
        let database_path = match &database_path {
            Some(subpath) => path.join(subpath),
            None => path.join(DEFAULT_SUBPATH),
        };
        let tree = crate::sled::open(&database_path)?;
        Ok(SledHarness { database_path, tree })
    }
}

impl<'k> PrimaryHarness<'k> for SledHarness {
    fn set_db_path(&mut self, database_path: Option<String>) -> Result<()> {
        self.tree.flush()?;

        let data_path =
            dirs::data_local_dir().map(|p| Path::from(p)).unwrap_or_else(|| Path::new("~/.sled"));
        self.database_path = match &database_path {
            Some(subpath) => data_path.join(subpath),
            None => data_path.join(DEFAULT_SUBPATH),
        };

        self.tree = crate::sled::open(&self.database_path)?;
        // self.tree = match sled::open(&self.database_path)? {
        //     Some(db) => Some(db),
        //     None => {
        //         return Err(Error::RuntimeError(format!(
        //             "failed to open database at {}",
        //             &self.database_path
        //         )));
        //     }
        // };
        Ok(())
    }
    fn get_db_path(&self) -> Result<Path> {
        Ok(self.database_path.clone())
    }
    fn db(&mut self) -> Result<&crate::sled::Db> {
        let path = self.get_db_path()?;
        Ok(&self.tree)
    }
}
