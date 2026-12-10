# Working without mocks

**[The code for this chapter lives here](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/working-without-mocks)**

In the [Mocking](mocking.md) chapter you wrote spies by hand, and they were exactly what that
chapter needed: a countdown that sleeps is hard to test without one. This chapter is about what
happens to hand-made test doubles when a project grows, and about a different kind of double that
ages better: the **fake**, kept honest by a **contract**.

The short version:

- A stub or a spy holds a guess about how the real dependency behaves. Every test makes its own
  guess, and nothing ever checks those guesses against the real thing.
- A fake is a small, working implementation of the dependency, usually in memory. You write it once
  and reuse it everywhere.
- A contract is a test that describes what *any* implementation must do. You run it against the
  fake and against the real implementation, so the fake can't quietly drift away from reality.

We'll build a small meal planner to see all of this in code. It starts with stubs and spies, moves
to fakes and contracts, gets a real file-backed implementation, and ends with a trick for testing
errors with fakes.

By the end of this chapter you will have seen:

- the different kinds of test doubles, and what each one is good at
- contracts as generic functions that take a factory closure
- `#[cfg(test)]` modules that are shared between the tests of several files
- how a contract can catch a wrong assumption the moment you write the real implementation
- the decorator pattern, written with function pointer fields

## A tour of test doubles

A **test double** stands in for a dependency of the code you're testing. That code is often
called the **subject under test**. You reach for a double when the real dependency would make
your test slow, flaky or hard to set up: it needs the network, it belongs to another team and
breaks on its own schedule, or it can't easily be made to fail when you want to test what happens
when it does.

In Rust you model a dependency with a trait, and the double is just another type that implements
it. Our example is a meal planner. It knows two things: the recipes we like, and what's in the
cupboard.

```rust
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
```

A `Recipe` has a name and a `Vec<Ingredient>`, and an `Ingredient` is a name with a quantity, like
"tomatoes, 4". Every method returns a `Result`, because a real recipe book or pantry lives
somewhere that can fail: a file, a database, a web service. `StoreError` is a boxed error so each
implementation can fail in its own way.

There are four kinds of doubles you'll hear about. They differ in how much they know.

A **stub** returns canned answers. It doesn't care what you ask:

```rust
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
```

A **spy** is a stub with a notebook. It also writes down how it was called, so the test can check
those calls afterwards:

```rust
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
```

A **mock** is set up in advance with the exact calls it should receive and what to answer to each.
A call it doesn't expect makes it panic. You rarely write mocks by hand. Crates like
[mockall](https://docs.rs/mockall) generate them from a trait.

A **fake** is a real, working implementation of the trait that takes a shortcut, usually by keeping
everything in memory. A fake pantry remembers what you stored and gives you less of it after you
remove some. No crate can generate one, because a fake has to *behave* like the real thing, and
only you know what that behaviour is.

Fakes have a few things going for them:

- They keep state. A test can store, schedule, remove and suggest, and the fake keeps track the
  way the real pantry would. Stubs and spies have no memory beyond what you hand them.
- You can check the outcome instead of the calls. Rather than asking "was `remove` called with these
  arguments?", you ask the pantry what's left, which is what you actually care about.
- You can run the whole application on them. Wire up fakes instead of a database and an external
  API, and the program starts in milliseconds on any laptop.

## The planner with stubs and spies

Here's the subject under test. A `Planner` borrows a recipe book and a pantry, suggests what we can
cook, and takes ingredients out of the pantry when we schedule a meal:

```rust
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
```

The planner holds a shared borrow of the book and an exclusive (`&mut`) borrow of the pantry,
because scheduling changes what's in it. `PlannerError` has two variants: `MissingIngredients`
with the list of what we're short of, and `Store` for failures of the storage underneath. A
`From<StoreError>` impl lets `?` turn one into the other. `missing_ingredients` compares what a
recipe needs with what's available.

The first set of tests uses the doubles from the tour above, plus a `StubPantry` with a `fails`
flag:

```rust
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
```

`lasagne()` and `banana_bread()` are small helpers that build the same recipes for every test. There
are two more tests in the same style: one checks that we can't schedule a lasagne with only
tomatoes in the cupboard, the other that we're only offered recipes we have everything for. They
all pass.

The code so far is in [v1](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/working-without-mocks/v1).

## Where stubs and spies hurt

Nothing is wrong with these tests today. The trouble starts as the project grows.

Every stub is a small claim about how a pantry behaves. `StubPantry` claims that `ingredients()`
returns whatever was put in. `SpyPantry` claims that removing is all it takes to use something up.
Nobody has checked these claims against the real pantry, because there isn't one yet. When there
is, and it turns out to behave differently, the tests will keep passing. They test the planner
against the pantry we imagined.

Picture this at the size of a real service. It talks to a payment provider, a warehouse system and
a mail service, all owned by other teams and all half-documented. Over a few months you learn how
they really behave, one surprise at a time: the warehouse returns an empty list instead of an
error for unknown products, the payment provider rounds amounts in a way nobody wrote down. Each
surprise means hunting through dozens of tests for the stubs that assumed otherwise, and you'll
miss some. The test suite gets harder to trust exactly when you need it most.

Stubs also have no memory, which limits the tests you can write. Try this one: *after we schedule
the lasagne, the planner shouldn't suggest lasagne again*. With `StubPantry`, `ingredients()`
returns the same list before and after scheduling, so lasagne is still suggested. To make the test
pass you'd teach the stub to shrink its list when `remove` is called, at which point you're writing
a pantry, just a hidden one inside a single test file.

Tests like this sit between unit tests and acceptance tests. They check that several pieces work
together on a real use case, without starting the whole system. You saw in the
[acceptance test chapters](intro-to-acceptance-tests.md) that black-box tests are valuable but
slow and costly to set up. You want many more of these middle-sized tests than black-box ones, and
they need doubles that keep state. They need fakes.

## Fakes and contracts

Before writing an in-memory pantry, decide what "behaves like a pantry" means. A fake that's
wrong is worse than a stub, because you'll trust it more. So write the behaviour down as a test
that any `Pantry` must pass. That test is the **contract**.

A contract can't name a concrete type, because it's meant for every implementation. In Rust that
makes it a generic function. It takes a closure that builds a fresh pantry, so each check starts
from an empty one:

```rust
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
    assert_eq!(stored, ingredients, "a pantry returns what was stored");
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
```

A few things to notice:

- Each check is named after a behaviour and states it again in the assertion message, so a failure
  tells you which promise was broken.
- The checks talk only to the `Pantry` trait. That's what lets one contract test many
  implementations, the same way a specification in the
  [previous chapter](scaling-acceptance-tests.md) tested the domain, an HTTP server and a gRPC
  server.
- `expect` is fine here: this is test code, and a panic is how a test fails.
- The factory is `impl FnMut() -> P` rather than `Fn`. An `FnMut` closure may change the variables
  it captured, which we'll need for the real implementation later. A plain function like
  `InMemoryPantry::default` works as well, because functions implement all the closure traits.

The same file holds a smaller `recipe_book_contract` with one check: a recipe book returns the
recipes that were added.

The contracts are only for tests, so `lib.rs` compiles the module only when testing:

```rust
#[cfg(test)]
mod contracts;
pub mod inmemory;
pub mod planner;
pub mod recipe;
```

Any test module in the crate can now `use crate::contracts::pantry_contract`. In a bigger project
the real implementations might live in other crates. Then you'd make the contracts a normal `pub`
module, or put them in a small crate of their own, so those crates can run them too.

> **Coming from Go:** in Go a contract is usually a struct holding a constructor function, with a
> `Test(t *testing.T)` method that calls `t.Run` for each case. In Rust a generic function and a
> closure are enough. There's no `t` to pass around, because a failed assertion panics. The
> downside is that the first broken promise stops the run, so you see one failure at a time.

### Write the test first

The test for the in-memory pantry is a single line, and it reads like a claim:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::pantry_contract;

    #[test]
    fn in_memory_pantry_honours_the_pantry_contract() {
        pantry_contract(InMemoryPantry::default);
    }
}
```

It goes into a new file, `src/inmemory.rs`, with `pub mod inmemory;` in `lib.rs`.

### Try to run the test

```text
error[E0433]: cannot find type `InMemoryPantry` in this scope
 --> code/working-without-mocks/v2/src/inmemory.rs:8:25
  |
8 |         pantry_contract(InMemoryPantry::default);
  |                         ^^^^^^^^^^^^^^ use of undeclared type `InMemoryPantry`
```

### Make it compile, then watch it fail

Add a type that implements the trait and does nothing:

```rust
use crate::planner::{Pantry, StoreError};
use crate::recipe::Ingredient;

#[derive(Debug, Default)]
pub struct InMemoryPantry {}

impl Pantry for InMemoryPantry {
    fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError> {
        Ok(vec![])
    }

    fn store(&mut self, _ingredients: &[Ingredient]) -> Result<(), StoreError> {
        Ok(())
    }

    fn remove(&mut self, _ingredients: &[Ingredient]) -> Result<(), StoreError> {
        Ok(())
    }
}
```

`#[derive(Default)]` gives us `InMemoryPantry::default()`, which is the factory the test passes in.

```text
---- inmemory::tests::in_memory_pantry_honours_the_pantry_contract stdout ----

thread 'inmemory::tests::in_memory_pantry_honours_the_pantry_contract' (28666746) panicked at code/working-without-mocks/v2/src/contracts.rs:24:5:
assertion `left == right` failed: a pantry returns what was stored
  left: []
 right: [Ingredient { name: "tomatoes", quantity: 4 }, Ingredient { name: "basil", quantity: 1 }]
```

The panic points into `contracts.rs`, and the message names the promise we broke.

### Write enough code to make it pass

Keep the ingredients in a `Vec`. Storing adds to an entry that's already there or pushes a new
one, and removing subtracts:

```rust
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
        Ok(())
    }
}
```

`saturating_sub` stops at zero instead of overflowing, which for a `u32` would panic in a debug
build. That looks finished, but the contract disagrees:

```text
thread 'inmemory::tests::in_memory_pantry_honours_the_pantry_contract' (28667360) panicked at code/working-without-mocks/v2/src/contracts.rs:69:5:
assertion `left == right` failed: ingredients that ran out are not listed
  left: [Ingredient { name: "bananas", quantity: 0 }]
 right: []
```

This is the kind of detail a stub would never surface. "Zero bananas" and "no bananas" mean the
same thing to the planner today, but a screen that lists your cupboard would show a sad row of
nothing. The contract says empty entries go away, so drop them at the end of `remove`:

```rust
        self.ingredients.retain(|held| held.quantity > 0);
        Ok(())
```

`retain` keeps only the elements for which the closure returns `true`. The contract passes. The
in-memory recipe book is even simpler: `add_recipes` calls `extend_from_slice`, `recipes` returns
a clone, and a second test runs it against `recipe_book_contract`.

### Refactor

Now the planner tests can use the fakes instead of the hand-made doubles. Two helpers set up a
fake with some contents:

```rust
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
```

The spy test becomes a test about the outcome. We don't care how the planner talks to the pantry,
only that the right things are left in the cupboard afterwards:

```rust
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
```

The borrow checker helps here. The planner borrows the pantry mutably only for the length of the
`// when` statement, so in `// then` the test has the pantry back and can look inside.

The test that stubs couldn't express is now easy:

```rust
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
```

The other tests swap `StubRecipeBook { recipes: … }` for `book_with(…)` and `StubPantry { … }` for
`pantry_with(…)` and otherwise stay the same. One stub survives:

```rust
/// Always fails. Stubs are still handy for an error that a fake never produces.
struct BrokenPantry;

impl Pantry for BrokenPantry {
    fn ingredients(&self) -> Result<Vec<Ingredient>, StoreError> {
        Err("the pantry is locked".into())
    }

    fn store(&mut self, _ingredients: &[Ingredient]) -> Result<(), StoreError> {
        Err("the pantry is locked".into())
    }

    fn remove(&mut self, _ingredients: &[Ingredient]) -> Result<(), StoreError> {
        Err("the pantry is locked".into())
    }
}
```

An in-memory `Vec` can't fail, so for the error test a stub is still the right tool. We'll come back
to errors at the end of the chapter.

Look at what the planner tests know now. They create a book and a pantry, put things in, run the
planner, and look at what's left. None of them describes how a pantry works inside, so none of
them needs to change when we learn something new about pantries. That knowledge lives in one
place: the fake, checked by the contract. The trait hides the pantry's workings from the planner,
and now the tests get the same benefit. With stubs, every test had to know a little about how a
pantry works.

All seven tests pass.

The code so far is in [v2](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/working-without-mocks/v2).

## The real pantry

A planner that forgets the cupboard every time it stops isn't much use. We need a pantry that
survives a restart, and the contract tells us what it has to do.

The Go version of this example stores the pantry in SQLite. We'll keep it in a JSON file instead.
The SQLite crates for Rust build the C library from source, which brings a C compiler into the
build. The workspace also sticks to a short list of dependencies, and SQL and connection handling
would take the focus away from the point of this chapter. That point is the same whatever sits
behind the trait: a file, SQLite, Postgres in a container or another team's web API all get
checked by the same contract. A file is just the smallest real storage there is.

Add `serde_json` as a dependency and [`tempfile`](https://docs.rs/tempfile) as a dev-dependency.
`tempfile` creates directories that clean themselves up, which keeps tests from leaving files
around or reading each other's leftovers.

### Write the test first

```rust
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
```

This is why the contract takes an `FnMut`. Every check needs an empty pantry, so every pantry gets
its own file. The closure counts how many it has made and puts the count in the file name. Changing
`pantries_made` from inside the closure is a mutation of captured state, and only an `FnMut`
closure may do that. With `Fn` in the contract's signature, this wouldn't compile.

### Try to run the test

```text
error[E0433]: cannot find type `FilePantry` in this scope
  --> code/working-without-mocks/v3/src/file_pantry.rs:13:13
   |
13 |             FilePantry::new(dir.path().join(format!("pantry-{pantries_made}.json")))
   |             ^^^^^^^^^^ use of undeclared type `FilePantry`
```

### Make it compile, then watch it fail

A struct that remembers its path, a constructor, and a `Pantry` impl that does nothing, like the
first in-memory one. The compiler notices that nothing uses the path yet:

```text
warning: field `path` is never read
```

and the contract fails in the familiar place:

```text
thread 'file_pantry::tests::file_pantry_honours_the_pantry_contract' (28670414) panicked at code/working-without-mocks/v3/src/contracts.rs:24:5:
assertion `left == right` failed: a pantry returns what was stored
  left: []
 right: [Ingredient { name: "tomatoes", quantity: 4 }, Ingredient { name: "basil", quantity: 1 }]
```

### Write enough code to make it pass

The file holds a JSON object that maps names to quantities, like `{"basil": 1, "tomatoes": 4}`.
Each method loads the whole file, changes the map and writes it back. That's slow for a big
pantry and fine for a cupboard:

```rust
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
```

- A file that doesn't exist yet is an empty pantry, not an error. Any other I/O error, or JSON
  that doesn't parse, is passed up as a `StoreError` by `?`.
- `entry(…).or_insert(0)` gives a mutable reference to the quantity for a name, inserting a zero
  first if the name is new. You met the entry API in the [Maps](maps.md) chapter.
- `BTreeMap` rather than `HashMap` keeps the keys sorted, so the file is written in the same order
  every time and diffs nicely.

Run the tests:

```text
thread 'file_pantry::tests::file_pantry_honours_the_pantry_contract' (28670521) panicked at code/working-without-mocks/v3/src/contracts.rs:24:5:
assertion `left == right` failed: a pantry returns what was stored
  left: [Ingredient { name: "basil", quantity: 1 }, Ingredient { name: "tomatoes", quantity: 4 }]
 right: [Ingredient { name: "tomatoes", quantity: 4 }, Ingredient { name: "basil", quantity: 1 }]
```

Same ingredients, different order. The file pantry lists them alphabetically, because that's how a
`BTreeMap` iterates. The in-memory pantry returns them in the order they were stored, and when we
wrote the contract against it, that order slipped into the assertion without anyone deciding it
should.

## When the contract learns something

Which pantry is right? Ask the code that uses it. The planner looks ingredients up by name with
`quantity_of`. It never cares about their order. Insertion order was an accident of the first
implementation, and the contract wrote the accident down as if it were a rule. Would a pantry in
a database keep insertion order? Only if we sorted by some timestamp column on purpose. Nobody
needs that.

So the contract is what's wrong, and we change it to promise only what we mean:

```rust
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
```

Both pantries now pass the same contract, and all eight tests are green.

The code so far is in [v3](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/working-without-mocks/v3).

This small episode is how contracts work in a real project. Your understanding of a dependency
changes all the time. Its owners fix a bug, a colleague mentions an odd corner, production
surprises you. Each time, the change goes through the same steps:

1. Change the contract so it describes what you just learned, or add a check for it.
2. Check the changed contract with the **real** implementation first. If it fails there, you've
   misunderstood something, and you want to know before you build on it.
3. Run it against the fake, watch it fail, and change the fake until it passes.
4. Run the whole test suite. Tests that leaned on the old behaviour now fail, and each failure
   points at a piece of code that needs to learn the news too. That's the point. With stubs, those
   tests would have kept passing on the old assumption.
5. Refactor, then ship.

Fakes also pay off when you're working day to day. Every test in this chapter runs in well under a
millisecond, because nothing touches a network or a disk except the one contract test that's meant
to. A `main` that wires up the in-memory pantry gives you a version of the app that starts
instantly and can't be broken by someone else's outage. And when a test against a shared staging
system goes red, you can run the contracts against the real dependencies first. If a contract
fails, the bug is on the other side of the trait, and you can tell its owners exactly which promise
broke.

## Making a fake fail: decorators

Error paths are where stubs still win. A stub does whatever its test tells it, while a fake is
deliberately a black box that behaves like the real thing. Our in-memory pantry never fails, so
how do we test what the planner does when removing ingredients goes wrong?

`BrokenPantry` fails at everything, so it can't give us that case: the planner bails out on the
very first call, `ingredients()`, and never gets as far as `remove`. We could give the stub a flag
for each method and a list of ingredients to return. But a stub that returns ingredients, and
should probably subtract them too, is turning into a second fake, one without a contract.

The **decorator pattern** gives us a better option. A decorator implements the same trait as the
thing it wraps and passes every call through, except the ones it wants to change. Wrap the
in-memory fake in one, and a test can swap out just the method it cares about.

### Write the test first

```rust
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
```

Reading the ingredients works, because that call goes to the fake. Removing fails. The last
assertion checks that the failed removal didn't take anything out of the cupboard, which is easy to
ask because the fake underneath is still a working pantry.

### Write enough code to make it pass

The decorator lives in the planner's test module. It holds the pantry it wraps (its *delegate*)
and an optional replacement for each method we may want to override:

```rust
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
```

- `fn(&[Ingredient]) -> …` is a **function pointer** type. A closure that captures nothing, like
  `|_| Err("the cupboard door is stuck".into())`, converts to one automatically. That keeps the
  decorator free of extra generic parameters and boxes. If an override ever needs to capture
  something from the test, change the field to `Option<Box<dyn Fn(&[Ingredient]) -> …>>`.
- The type aliases are there for clippy. Writing the full function pointer type inside `Option<…>`
  trips its `type_complexity` lint.
- `store` has no override because no test needs one yet. Add it when one does.

The test passes straight away, since `schedule_meal` already passes the error up with `?`.
A test that has never failed hasn't proven anything, so break the code on purpose. Make the planner
ignore the error with `let _ = self.pantry.remove(&recipe.ingredients);` and run the tests:

```text
---- planner::tests::scheduling_fails_when_ingredients_cannot_be_removed stdout ----

thread 'planner::tests::scheduling_fails_when_ingredients_cannot_be_removed' (28678514) panicked at code/working-without-mocks/v4/src/planner.rs:238:9:
assertion failed: matches!(result, Err(PlannerError::Store(_)))
```

Good, the test notices. Put the `?` back.

### Refactor

The decorator also handles the case `BrokenPantry` covered, so the last hand-written stub can go:

```rust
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
```

The code is in [v4](https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/working-without-mocks/v4).

Use decorators with care. An override is a stub hiding inside a fake: it's an ad-hoc claim about
the dependency that no contract checks. "Removing can fail after reading succeeded" is a safe claim
for any storage, so it's fine here. When you find yourself overriding several methods to act out a
detailed story, stop and look at the test. A plain stub at the unit level might be simpler. Or the
behaviour is real, and it belongs in the fake and its contract.

## Is all this code worth it?

Count the lines and the fake looks expensive. In v1 we had three test doubles of a dozen lines each.
By v4 we have a fake, a contract, a real implementation and a decorator. But compare what each one
buys:

- The stubs and spies were written for one test file each, and every new test needs its own setup
  of them. The fake is written once, and every new test just uses it.
- The stubs hold guesses that nothing checks. The fake is checked by the contract on every
  `cargo test`, and so is the real pantry.
- The contract is also the best documentation of what a `Pantry` is. It's executable, and it can't
  go out of date without a test failing.

No customer ever runs your tests, but tests aren't there for customers. They're there so you can
change the code quickly and safely. Code that makes it cheap to set up any scenario you can think of
is code you'll be glad to have the next time production does something strange.

## Where this fits in the TDD cycle

Don't start a feature by writing a contract. Designing storage before you know what the domain needs
from it is guesswork, and you'll build things nobody calls. The flow that works well is outside-in,
as in the [acceptance test chapters](scaling-acceptance-tests.md):

1. Write a failing acceptance test for the feature.
2. Write the domain code to make it pass. Along the way you'll discover what the domain needs from
   the outside world, and you describe that as a trait, like `Pantry`.
3. Implement the trait with an in-memory fake, so every test can run quickly and the design can
   settle without a database in the way.
4. Before you ship, write down everything you assumed about the fake as a contract.
5. Use the contract to drive out the real implementation, just as we did with `FilePantry`.
6. Ship.

## Testing code that talks to a database

This is also the answer to "how should I test my database code?". Don't replace the database
driver with a mock and assert that a certain SQL string was sent. Such tests are painful to write,
break on every harmless rewording of a query, and still don't tell you whether the query works.
What matters is behaviour: what you get back after you store something.

So put the database behind a trait, write a contract for it, and run that contract against two
implementations. The in-memory fake runs on every `cargo test`. The real one runs against a real
database, for example in a Docker container started with `testcontainers` as in the
[previous chapter](scaling-acceptance-tests.md), marked `#[ignore = "needs Docker"]` so it runs in
CI or with `cargo test -- --ignored`. One thing to plan for: the contract asks for a fresh store for
every check. With one database shared by all checks, the factory closure has to give each pantry its
own clean space, for example its own table or a household id it filters by, just as our factory gave
each `FilePantry` its own file.

The rest of the system then tests against the fake, and only the database adapter pays for the
container.

## Wrapping up

Big systems are built by several teams at once, each depending on the others' services while those
are still changing. Agreeing on an API in a document or a meeting doesn't stop the surprises. What
helps is writing down what you rely on as a contract and running it against the real services in
your pipeline. When a contract breaks, you find out early, you know exactly which assumption broke,
and you can show the other team a failing test instead of a vague bug report.

The same habits help on small projects with stable dependencies. A set of fakes with contracts lets
you put together any part of your system in a test, in memory, and try out a scenario in seconds.
That's what makes a codebase easy to change: you can understand and test one part without dragging
the rest along.

Stubs and spies still have their place. They're quick, and for a one-off error they're often the
simplest thing. Just keep an eye on how many guesses about the outside world are spread across your
tests, and when it starts to hurt, gather those guesses into a fake and a contract.

In Rust terms, you've seen:

- a contract as a generic function, `fn pantry_contract<P: Pantry>(new_pantry: impl FnMut() -> P)`,
  with an `FnMut` factory so the caller can count, name files or clean up between checks
- `#[cfg(test)] mod contracts;` to share test-only code between the test modules of a crate
- `Default` as a ready-made factory: `pantry_contract(InMemoryPantry::default)`
- `tempfile::tempdir()` for tests that touch the file system, and `BTreeMap` for files that are
  written in a stable order
- a decorator whose overrides are `Option<fn(…)>` function pointers, filled in with non-capturing
  closures

In TDD terms:

- a fake lets tests check the outcome ("what's left in the cupboard?") instead of the calls made
- a contract turns your assumptions about a dependency into a test that runs against both the fake
  and the real thing
- when the real implementation disagrees with the contract, decide which one is wrong before you
  change anything. Sometimes the contract promised more than you need.
- a test that passes the first time hasn't proven anything yet. Break the code on purpose and watch
  it fail.
