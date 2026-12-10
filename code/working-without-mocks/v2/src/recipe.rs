//! Recipes and the ingredients they need.

/// Some amount of one ingredient, like 3 tomatoes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    pub name: String,
    pub quantity: u32,
}

impl Ingredient {
    pub fn new(name: &str, quantity: u32) -> Ingredient {
        Ingredient {
            name: name.to_string(),
            quantity,
        }
    }
}

/// A dish and everything that goes into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub name: String,
    pub ingredients: Vec<Ingredient>,
}

/// How much of the ingredient called `name` there is in `ingredients`.
pub fn quantity_of(ingredients: &[Ingredient], name: &str) -> u32 {
    ingredients
        .iter()
        .filter(|ingredient| ingredient.name == name)
        .map(|ingredient| ingredient.quantity)
        .sum()
}
