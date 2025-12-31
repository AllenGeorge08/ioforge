use std::env;
use std::error::Error;
use std::fs;
use std::process::exit;
use rust_cli::search;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {:?}",err);
        exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file: {}", config.file_path);

    // run(config);
    if let Err(e) = run(config){
        println!("Application error: {e}");  //e we don't need unwrap or else here, we only need to check the error
        exit(1);
    }
}

//e the box will return a type that implements the error trait but we don't what that is...
fn run(config: Config) -> Result<(),Box<dyn Error>>{
     let contents =
        fs::read_to_string(config.file_path)?;

    for line in search(&config.query, &contents){
        println!("{line}");
    }
    Ok(())
}

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not Enough Arguments, Minimum 3");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}
