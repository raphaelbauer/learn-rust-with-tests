//! Plans meals: suggests what we can cook and takes ingredients out of the pantry.

use std::fmt;

use crate::recipe::{Ingredient, Recipe, quantity_of};

/// Whatever goes wrong in the storage behind a recipe book or a pantry.
pub type StoreError = Box<dyn std::error::Error + Send + Sync>;

/// Where our recipes are kept.
pub trait RecipeBook {
    fn recipes(&self) -> Result<Vec<Recipe>, StoreError>;
    fn add_recipes(&mut self, recipes: &[Recipe]) -> Result<(), StoreError>;
}

/// What we have in the kitchen cupboard.
pub trait Pantry {
    fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError>;
    fn store(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError>;
    fn remove(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError>;
}

/// Why a meal could not be planned.
#[derive(Debug)]
pub enum PlannerError {
    /// The pantry doesn't hold enough of these.
    MissingIngredients(Vec<Ingredient>),
    /// The recipe book or the pantry failed.
    Store(StoreError),
}

impl fmt::Display for PlannerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlannerError::MissingIngredients(missing) => {
                write!(f, "missing ingredients: {missing:?}")
            }
            PlannerError::Store(err) => write!(f, "storage failed: {err}"),
        }
    }
}

impl std::error::Error for PlannerError {}

impl From<StoreError> for PlannerError {
    fn from(err: StoreError) -> Self {
        PlannerError::Store(err)
    }
}

/// Plans meals with the recipes in a recipe book and the ingredients in a pantry.
pub struct Planner<'a, B, P> {
    recipe_book: &'a B,
    pantry: &'a mut P,
}

impl<'a, B: RecipeBook, P: Pantry> Planner<'a, B, P> {
    pub fn new(recipe_book: &'a B, pantry: &'a mut P) -> Self {
        Planner {
            recipe_book,
            pantry,
        }
    }

    /// The recipes we can cook with what's in the pantry right now.
    pub fn suggest_recipes(&self) -> Result<Vec<Recipe>, PlannerError> {
        let available = self.pantry.ingredients()?;
        let recipes = self.recipe_book.recipes()?;
        Ok(recipes
            .into_iter()
            .filter(|recipe| missing_ingredients(&available, recipe).is_empty())
            .collect())
    }

    /// Plans to cook `recipe`, which uses up its ingredients.
    pub fn schedule_meal(&mut self, recipe: &Recipe) -> Result<(), PlannerError> {
        let available = self.pantry.ingredients()?;
        let missing = missing_ingredients(&available, recipe);
        if !missing.is_empty() {
            return Err(PlannerError::MissingIngredients(missing));
        }
        self.pantry.remove(&recipe.ingredients)?;
        Ok(())
    }
}

fn missing_ingredients(available: &[Ingredient], recipe: &Recipe) -> Vec<Ingredient> {
    recipe
        .ingredients
        .iter()
        .filter(|needed| quantity_of(available, &needed.name) < needed.quantity)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Always returns the same recipes.
    struct StubRecipeBook {
        recipes: Vec<Recipe>,
    }

    impl RecipeBook for StubRecipeBook {
        fn recipes(&self) -> Result<Vec<Recipe>, StoreError> {
            Ok(self.recipes.clone())
        }

        fn add_recipes(&mut self, _recipes: &[Recipe]) -> Result<(), StoreError> {
            Ok(())
        }
    }

    /// Always returns the same ingredients, or always fails.
    struct StubPantry {
        ingredients: Vec<Ingredient>,
        fails: bool,
    }

    impl Pantry for StubPantry {
        fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError> {
            if self.fails {
                return Err("the pantry is locked".into());
            }
            Ok(self.ingredients.clone())
        }

        fn store(&mut self, _ingredients: &[Ingredient]) -> Result<(), StoreError> {
            Ok(())
        }

        fn remove(&mut self, _ingredients: &[Ingredient]) -> Result<(), StoreError> {
            Ok(())
        }
    }

    /// Like a stub, but also remembers what it was asked to remove.
    struct SpyPantry {
        ingredients: Vec<Ingredient>,
        remove_calls: Vec<Vec<Ingredient>>,
    }

    impl Pantry for SpyPantry {
        fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError> {
            Ok(self.ingredients.clone())
        }

        fn store(&mut self, _ingredients: &[Ingredient]) -> Result<(), StoreError> {
            Ok(())
        }

        fn remove(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError> {
            self.remove_calls.push(ingredients.to_vec());
            Ok(())
        }
    }

    fn lasagne() -> Recipe {
        Recipe {
            name: "Lasagne".to_string(),
            ingredients: vec![
                Ingredient::new("pasta sheets", 12),
                Ingredient::new("tomatoes", 4),
                Ingredient::new("cheese", 1),
            ],
        }
    }

    fn banana_bread() -> Recipe {
        Recipe {
            name: "Banana bread".to_string(),
            ingredients: vec![Ingredient::new("bananas", 3), Ingredient::new("flour", 1)],
        }
    }

    #[test]
    fn scheduling_a_meal_removes_its_ingredients_from_the_pantry() {
        // given
        let book = StubRecipeBook {
            recipes: vec![lasagne()],
        };
        let mut pantry = SpyPantry {
            ingredients: lasagne().ingredients,
            remove_calls: vec![],
        };

        // when
        Planner::new(&book, &mut pantry)
            .schedule_meal(&lasagne())
            .unwrap();

        // then
        assert_eq!(pantry.remove_calls, vec![lasagne().ingredients]);
    }

    #[test]
    fn cannot_schedule_a_meal_without_its_ingredients() {
        // given
        let book = StubRecipeBook {
            recipes: vec![lasagne()],
        };
        let mut pantry = StubPantry {
            ingredients: vec![Ingredient::new("tomatoes", 4)],
            fails: false,
        };

        // when
        let result = Planner::new(&book, &mut pantry).schedule_meal(&lasagne());

        // then
        let Err(PlannerError::MissingIngredients(missing)) = result else {
            panic!("expected missing ingredients, got {result:?}");
        };
        assert_eq!(
            missing,
            vec![
                Ingredient::new("pasta sheets", 12),
                Ingredient::new("cheese", 1)
            ]
        );
    }

    #[test]
    fn scheduling_fails_when_the_pantry_fails() {
        // given
        let book = StubRecipeBook {
            recipes: vec![lasagne()],
        };
        let mut pantry = StubPantry {
            ingredients: vec![],
            fails: true,
        };

        // when
        let result = Planner::new(&book, &mut pantry).schedule_meal(&lasagne());

        // then
        assert!(matches!(result, Err(PlannerError::Store(_))));
    }

    #[test]
    fn suggests_only_recipes_we_have_the_ingredients_for() {
        // given
        let book = StubRecipeBook {
            recipes: vec![lasagne(), banana_bread()],
        };
        let mut pantry = StubPantry {
            ingredients: banana_bread().ingredients,
            fails: false,
        };

        // when
        let suggestions = Planner::new(&book, &mut pantry).suggest_recipes().unwrap();

        // then
        assert_eq!(suggestions, vec![banana_bread()]);
    }
}
