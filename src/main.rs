use std::env;
use std::error::Error;
use std::fs;
use std::process::exit;
use rust_cli::{search,search_case_insensitive};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {:?}",err); //e to print errors on the terminal, not the output
        exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file: {}", config.file_path);

    // run(config);
    if let Err(e) = run(config){
        eprintln!("Application error: {e}");  //e we don't need unwrap or else here, we only need to check the error
        exit(1);
    }
}

//e the box will return a type that implements the error trait but we don't what that is...
fn run(config: Config) -> Result<(),Box<dyn Error>>{
     let contents =
        fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else{
        search(&config.query, &contents)
    };

    for line in results{
        println!("{line}");
    }

    Ok(())
}

struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not Enough Arguments, Minimum 3");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config { query, file_path,ignore_case })
    }
}


#[cfg(test)]
mod tests{
    use std::vec;

    use super::*;

    #[test]
    fn case_sensitive(){
        let query  = "duct";
        let contents = "\
Rust:
safe,fast,productive,
Pick three.";

        assert_eq!(vec!["safe,fast,productive,"],search(query, contents));
    }


    #[test]
    fn case_insensitive(){
        let query = "rUst";
        let contents = "\
Rust:
safe,fast,productive.
Pick three.
Trust me.";

        assert_eq!(vec!["Rust:","Trust me."],search_case_insensitive(query, contents));

    }

}