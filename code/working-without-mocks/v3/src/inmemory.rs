//! Fakes: real, working implementations that keep everything in memory.
//! They're fast and simple, and they forget everything when the program stops.

use crate::planner::{Pantry, RecipeBook, StoreError};
use crate::recipe::{Ingredient, Recipe};

/// A pantry that lives in memory.
#[derive(Debug, Default)]
pub struct InMemoryPantry {
    ingredients: Vec<Ingredient>,
}

impl Pantry for InMemoryPantry {
    fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError> {
        Ok(self.ingredients.clone())
    }

    fn store(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError> {
        for new in ingredients {
            match self
                .ingredients
                .iter_mut()
                .find(|held| held.name == new.name)
            {
                Some(held) => held.quantity += new.quantity,
                None => self.ingredients.push(new.clone()),
            }
        }
        Ok(())
    }

    fn remove(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError> {
        for used in ingredients {
            if let Some(held) = self
                .ingredients
                .iter_mut()
                .find(|held| held.name == used.name)
            {
                held.quantity = held.quantity.saturating_sub(used.quantity);
            }
        }
        self.ingredients.retain(|held| held.quantity > 0);
        Ok(())
    }
}

/// A recipe book that lives in memory.
#[derive(Debug, Default)]
pub struct InMemoryRecipeBook {
    recipes: Vec<Recipe>,
}

impl RecipeBook for InMemoryRecipeBook {
    fn recipes(&self) -> Result<Vec<Recipe>, StoreError> {
        Ok(self.recipes.clone())
    }

    fn add_recipes(&mut self, recipes: &[Recipe]) -> Result<(), StoreError> {
        self.recipes.extend_from_slice(recipes);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{pantry_contract, recipe_book_contract};

    #[test]
    fn in_memory_pantry_honours_the_pantry_contract() {
        pantry_contract(InMemoryPantry::default);
    }

    #[test]
    fn in_memory_recipe_book_honours_the_recipe_book_contract() {
        recipe_book_contract(InMemoryRecipeBook::default);
    }
}
