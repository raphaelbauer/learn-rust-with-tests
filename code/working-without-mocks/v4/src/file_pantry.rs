//! The real pantry: kept in a JSON file, so it survives a restart.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::planner::{Pantry, StoreError};
use crate::recipe::Ingredient;

/// A pantry stored as a JSON object that maps ingredient names to quantities,
/// like `{"basil": 1, "tomatoes": 4}`.
pub struct FilePantry {
    path: PathBuf,
}

impl FilePantry {
    /// A pantry kept in the file at `path`. A missing file means an empty pantry.
    pub fn new(path: impl Into<PathBuf>) -> FilePantry {
        FilePantry { path: path.into() }
    }

    fn load(&self) -> Result<BTreeMap<String, u32>, StoreError> {
        match fs::read_to_string(&self.path) {
            Ok(json) => Ok(serde_json::from_str(&json)?),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(err) => Err(err.into()),
        }
    }

    fn save(&self, stock: &BTreeMap<String, u32>) -> Result<(), StoreError> {
        fs::write(&self.path, serde_json::to_string_pretty(stock)?)?;
        Ok(())
    }
}

impl Pantry for FilePantry {
    fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError> {
        let stock = self.load()?;
        Ok(stock
            .into_iter()
            .map(|(name, quantity)| Ingredient { name, quantity })
            .collect())
    }

    fn store(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError> {
        let mut stock = self.load()?;
        for new in ingredients {
            *stock.entry(new.name.clone()).or_insert(0) += new.quantity;
        }
        self.save(&stock)
    }

    fn remove(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError> {
        let mut stock = self.load()?;
        for used in ingredients {
            if let Some(quantity) = stock.get_mut(&used.name) {
                *quantity = quantity.saturating_sub(used.quantity);
            }
        }
        stock.retain(|_, quantity| *quantity > 0);
        self.save(&stock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::pantry_contract;

    #[test]
    fn file_pantry_honours_the_pantry_contract() {
        let dir = tempfile::tempdir().unwrap();
        let mut pantries_made = 0;

        pantry_contract(|| {
            pantries_made += 1;
            FilePantry::new(dir.path().join(format!("pantry-{pantries_made}.json")))
        });
    }
}
