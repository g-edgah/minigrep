use std::{env, fs, error::Error, process};
use clap::Parser;

//lib
use minigrep;

fn main() {
    let config = Config::parse(); //::try_parse().unwrap_or_else(|error| {
       //error.exit()
        // println!("error:  {}", error);
        // process::exit(1);
    //});

    //dbg!("running {}", config);
    println!("searching for {}", config.query);
    println!("in file path {}\n\n", config.file_path);

    if let Err(e) = run(config) {
        eprintln!("application error: {e}");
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

#[derive(Debug, Parser)]
#[command(version = "0.1.2", about = "search for a sting in a file. a minigrep")]
pub struct Config {
    #[arg(skip = env!("CARGO_PKG_NAME").to_string())]
    pub bin_name: String,

    #[arg(short, long)]
    pub query: String,

    #[arg(short, long)]
    pub file_path: String,

    #[arg(short, long)]
    pub ignore_case: bool //automatically marked optional by clap cause its a bool type. another type that is automatically marked optional is Option<String>. clap also automatically converts it fromsnake_case to kebab-case allowing --ignore-case flag

    //example use case
    // cargo run -- -q body -f poem.txt -i
    // or
    // cargo run -- --query body --file poem.txt --ignore-case
    // and any mix and match variations 
}


// replaced by Parse
// impl Config {
//     fn new(args: &[String]) -> Result<Config, &'static str> {
        
//         if args.len() < 3 {
//             return Err("all required arguments must be provided");
//         }

//         let bin_name = &args[0];
//         let query = &args[1];
//         let file_path = &args[2];
//         //let ignore_case = &args[3];
//         let ignore_case = env::var("IGNORE_CASE")
//             .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
//             .unwrap_or(false);


//         Ok(Config {
//             bin_name: bin_name.to_string(),

//             query: query.to_string(),
//             file_path: file_path.to_string(),
//             ignore_case,
//             // ignore_case: match ignore_case.as_str()  { 
//             //     "true" => true,
//             //     "false" => false,
//             //     _ => false
//             // }
//         })
//     }

//     fn test(&self) -> String {
//         let bin = self.bin_name.clone();
//         bin
//     }
// }
