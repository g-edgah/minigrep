use std::env;
use std::error::Error;
use std::fs;
use std::process;

//lib
use minigrep;

fn main() {
    let args: Vec<String> = env::args().collect();
    //dbg!(args);

    let config = Config::new(&args).unwrap_or_else(|error| {
        println!("error:  {}", error);
        process::exit(1);
    });

    //dbg!("running {}", config);
    println!("searching for {}", config.query);
    println!("in file path {}\n\n", config.file_path);

    if let Err(e) = run(config) {
        println!("application error: {e}");
        process::exit(1);
    };
}

fn run<'a>(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(&config.file_path)?;

    let returned_vec= if config.ignore_case {
        minigrep::search_case_insensitive(&config.query, &contents)
    } else {
        minigrep::search_case_sensitive(&config.query, &contents)
    };

    if returned_vec.is_empty() {
        println!("no matches found");
    } else {
        for line in returned_vec {
            println!("{}", line);
        }
    }

    Ok(())
}

#[derive(Debug)]
pub struct Config {
    pub bin_name: String,
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool

}



impl Config {
    fn new(args: &[String]) -> Result<Config, &'static str> {
        
        if args.len() < 3 {
            return Err("all required arguments must be provided");
        }

        let bin_name = &args[0];
        let query = &args[1];
        let file_path = &args[2];
        let ignore_case = &args[3];


        Ok(Config {
            bin_name: bin_name.to_string(),

            query: query.to_string(),
            file_path: file_path.to_string(),
            ignore_case: match ignore_case.as_str()  { 
                "true" => true,
                "false" => false,
                _ => false
            }
        })
    }

    fn test(&self) -> String {
        let bin = self.bin_name.clone();
        bin
    }
}
