use std::io;
use std::sync::Arc;

use command_line_v3::{Cli, FileSystemPlayerStore};

const DB_FILE_NAME: &str = "game.db.json";

fn main() -> io::Result<()> {
    let store = Arc::new(FileSystemPlayerStore::from_path(DB_FILE_NAME)?);

    println!("Let's play poker");
    println!("Type {{Name}} wins to record a win");

    Cli::new(store, io::stdin().lock()).play_poker()
}
