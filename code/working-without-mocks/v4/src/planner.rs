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
    use crate::inmemory::{InMemoryPantry, InMemoryRecipeBook};

    type IngredientsFn = fn() -> Result<Vec<Ingredient>, StoreError>;
    type RemoveFn = fn(&[Ingredient]) -> Result<(), StoreError>;

    /// A decorator for tests: it behaves exactly like the pantry it wraps,
    /// unless a test swaps out one of its methods.
    struct PantryDecorator<P> {
        delegate: P,
        ingredients_fn: Option<IngredientsFn>,
        remove_fn: Option<RemoveFn>,
    }

    impl<P> PantryDecorator<P> {
        fn new(delegate: P) -> Self {
            PantryDecorator {
                delegate,
                ingredients_fn: None,
                remove_fn: None,
            }
        }
    }

    impl<P: Pantry> Pantry for PantryDecorator<P> {
        fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError> {
            match self.ingredients_fn {
                Some(ingredients) => ingredients(),
                None => self.delegate.ingredients(),
            }
        }

        fn store(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError> {
            self.delegate.store(ingredients)
        }

        fn remove(&mut self, ingredients: &[Ingredient]) -> Result<(), StoreError> {
            match self.remove_fn {
                Some(remove) => remove(ingredients),
                None => self.delegate.remove(ingredients),
            }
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

    fn book_with(recipes: &[Recipe]) -> InMemoryRecipeBook {
        let mut book = InMemoryRecipeBook::default();
        book.add_recipes(recipes).unwrap();
        book
    }

    fn pantry_with(ingredients: &[Ingredient]) -> InMemoryPantry {
        let mut pantry = InMemoryPantry::default();
        pantry.store(ingredients).unwrap();
        pantry
    }

    #[test]
    fn scheduling_a_meal_uses_up_its_ingredients() {
        // given
        let book = book_with(&[lasagne()]);
        let mut pantry = pantry_with(&lasagne().ingredients);
        pantry.store(&[Ingredient::new("tomatoes", 2)]).unwrap();

        // when
        Planner::new(&book, &mut pantry)
            .schedule_meal(&lasagne())
            .unwrap();

        // then
        assert_eq!(
            pantry.ingredients().unwrap(),
            vec![Ingredient::new("tomatoes", 2)]
        );
    }

    #[test]
    fn cannot_schedule_a_meal_without_its_ingredients() {
        // given
        let book = book_with(&[lasagne()]);
        let mut pantry = pantry_with(&[Ingredient::new("tomatoes", 4)]);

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
    fn scheduling_fails_when_the_pantry_cannot_be_read() {
        // given
        let book = book_with(&[lasagne()]);
        let mut pantry = PantryDecorator::new(pantry_with(&lasagne().ingredients));
        pantry.ingredients_fn = Some(|| Err("the pantry is locked".into()));

        // when
        let result = Planner::new(&book, &mut pantry).schedule_meal(&lasagne());

        // then
        assert!(matches!(result, Err(PlannerError::Store(_))));
    }

    #[test]
    fn scheduling_fails_when_ingredients_cannot_be_removed() {
        // given
        let book = book_with(&[lasagne()]);
        let mut pantry = PantryDecorator::new(pantry_with(&lasagne().ingredients));
        pantry.remove_fn = Some(|_| Err("the cupboard door is stuck".into()));

        // when
        let result = Planner::new(&book, &mut pantry).schedule_meal(&lasagne());

        // then
        assert!(matches!(result, Err(PlannerError::Store(_))));
        assert_eq!(pantry.ingredients().unwrap(), lasagne().ingredients);
    }

    #[test]
    fn suggests_only_recipes_we_have_the_ingredients_for() {
        // given
        let book = book_with(&[lasagne(), banana_bread()]);
        let mut pantry = pantry_with(&banana_bread().ingredients);

        // when
        let suggestions = Planner::new(&book, &mut pantry).suggest_recipes().unwrap();

        // then
        assert_eq!(suggestions, vec![banana_bread()]);
    }

    #[test]
    fn a_meal_we_scheduled_is_no_longer_suggested() {
        // given
        let book = book_with(&[lasagne()]);
        let mut pantry = pantry_with(&lasagne().ingredients);
        let mut planner = Planner::new(&book, &mut pantry);
        assert_eq!(planner.suggest_recipes().unwrap(), vec![lasagne()]);

        // when
        planner.schedule_meal(&lasagne()).unwrap();

        // then
        assert_eq!(planner.suggest_recipes().unwrap(), vec![]);
    }
}
