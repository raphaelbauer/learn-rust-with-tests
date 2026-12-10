//! Contracts: the behaviour every implementation of a trait must have,
//! written once and run against each implementation.
//!
//! This is test code, so it panics when an implementation misbehaves.

use crate::planner::{Pantry, RecipeBook};
use crate::recipe::{Ingredient, Recipe, quantity_of};

/// Checks that the pantries made by `new_pantry` behave like a pantry should.
/// Every check gets a fresh, empty pantry.
pub fn pantry_contract<P: Pantry>(mut new_pantry: impl FnMut() -> P) {
    returns_what_was_stored(new_pantry());
    adds_up_quantities_of_the_same_ingredient(new_pantry());
    removes_quantities(new_pantry());
    forgets_ingredients_that_run_out(new_pantry());
}

fn returns_what_was_stored(mut pantry: impl Pantry) {
    let ingredients = vec![Ingredient::new("tomatoes", 4), Ingredient::new("basil", 1)];

    pantry.store(&ingredients).expect("could not store");

    let stored = pantry.ingredients().expect("could not read");
    assert_eq!(
        sorted(stored),
        sorted(ingredients),
        "a pantry returns what was stored, in any order"
    );
}

/// Pantries don't promise any order, so compare ingredients sorted by name.
fn sorted(mut ingredients: Vec<Ingredient>) -> Vec<Ingredient> {
    ingredients.sort_by(|a, b| a.name.cmp(&b.name));
    ingredients
}

fn adds_up_quantities_of_the_same_ingredient(mut pantry: impl Pantry) {
    for _ in 0..3 {
        pantry
            .store(&[Ingredient::new("oranges", 1)])
            .expect("could not store");
    }

    let stored = pantry.ingredients().expect("could not read");
    assert_eq!(
        quantity_of(&stored, "oranges"),
        3,
        "storing an ingredient again adds to its quantity"
    );
}

fn removes_quantities(mut pantry: impl Pantry) {
    pantry
        .store(&[Ingredient::new("apples", 3)])
        .expect("could not store");

    pantry
        .remove(&[Ingredient::new("apples", 1)])
        .expect("could not remove");

    let stored = pantry.ingredients().expect("could not read");
    assert_eq!(
        quantity_of(&stored, "apples"),
        2,
        "removing takes away the given quantity"
    );
}

fn forgets_ingredients_that_run_out(mut pantry: impl Pantry) {
    pantry
        .store(&[Ingredient::new("bananas", 2)])
        .expect("could not store");

    pantry
        .remove(&[Ingredient::new("bananas", 2)])
        .expect("could not remove");

    let stored = pantry.ingredients().expect("could not read");
    assert_eq!(stored, vec![], "ingredients that ran out are not listed");
}

/// Checks that the recipe books made by `new_book` behave like a recipe book should.
pub fn recipe_book_contract<B: RecipeBook>(mut new_book: impl FnMut() -> B) {
    returns_the_recipes_that_were_added(new_book());
}

fn returns_the_recipes_that_were_added(mut book: impl RecipeBook) {
    let recipes = vec![
        Recipe {
            name: "Banana pancakes".to_string(),
            ingredients: vec![Ingredient::new("bananas", 2), Ingredient::new("eggs", 2)],
        },
        Recipe {
            name: "Plain pasta".to_string(),
            ingredients: vec![Ingredient::new("pasta", 1)],
        },
    ];

    book.add_recipes(&recipes).expect("could not add recipes");

    let got = book.recipes().expect("could not read recipes");
    assert_eq!(
        got, recipes,
        "a recipe book returns the recipes that were added"
    );
}
