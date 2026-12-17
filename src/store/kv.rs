use serde::{de::DeserializeOwned, Serialize};
use std::convert::TryInto;
use std::path::Path;

pub struct Store {
    db: sled::Db,
    tree: sled::Tree,
}

#[derive(Debug, Clone)]
pub struct Document<T> {
    pub id: u64,
    pub inner: T,
}

impl Store {
    pub fn open(path: &Path, tree_name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let db = sled::open(path)?;
        let tree = db.open_tree(tree_name)?;
        Ok(Store { db, tree })
    }

    pub fn create<T: Serialize>(&self, item: &T) -> Result<u64, Box<dyn std::error::Error>> {
        let id = self.db.generate_id()?;
        let key = id.to_be_bytes();
        let value = serde_json::to_vec(item)?;
        self.tree.insert(key, value)?;
        Ok(id)
    }

    pub fn all<T: DeserializeOwned>(&self) -> Result<Vec<Document<T>>, Box<dyn std::error::Error>> {
        let mut docs = Vec::new();
        for item in self.tree.iter() {
            let (key, value) = item?;
            let id = u64::from_be_bytes(key.as_ref().try_into()?);
            let inner: T = serde_json::from_slice(&value)?;
            docs.push(Document { id, inner });
        }
        Ok(docs)
    }

    pub fn delete(&self, id: u64) -> Result<(), Box<dyn std::error::Error>> {
        let key = id.to_be_bytes();
        self.tree.remove(key)?;
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.tree.len()
    }
}
