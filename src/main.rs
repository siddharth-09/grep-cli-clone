use anyhow::{Context,Result};
use clap::{Parser};

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Parser)]
struct Cli{
	/// The pattern to look for
	pattern:String,
	/// The path to the file to read
	path: std::path::PathBuf,
}

// fn main() {
//     // println!("Hello, world!");
// 	// let pattern = std::env::args().nth(1).expect("no pattern given");
// 	// let path = std::env::args().nth(2).expect("no path given");
// 	// let args = Cli{
// 	// 	pattern,
// 	// 	path: std::path::PathBuf::from(path),
// 	// };
// 	let args = Cli::parse();
// 	let content = std::fs::read_to_string(&args.path).expect("could not read file");
// 	let result = std::fs::read_to_string(&args.path);
// 	match result{
// 		Ok(content) => {println!("{}",content)},
// 		Err(error) =>{println!("Error : {}",error)}
// 	}
// 	for line in content.lines(){
// 		if line.contains(&args.pattern){
// 			println!("{}",line);
// 		}
// 	}
// 	println!("Pattern : {:?} , Path: {:?}",args.pattern,args.path);
// }

fn main() -> Result<()> {
    let args = Cli::parse();

    let content = std::fs::read_to_string(&args.path)
        .with_context(|| format!("could not read file `{}`", args.path.display()))?;

    for line in content.lines() {
        if line.contains(&args.pattern) {
            println!("{}", line);
        }
    }

    Ok(())
}