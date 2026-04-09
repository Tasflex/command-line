use std::env;
use std::fs;

// * For Errors

use std::error::Error;

// * For Exiting the program.

use std::process;

// fn main(){
//     let args : Vec<String> = env::args().collect();

//     let search_name = &args[1];
//     let file_name = &args[2];

//     println!("Searching for Farmer, {}", search_name);
//     println!("In the file {}", file_name);

//     let content = fs::read_to_string(file_name)
//     .expect("Error reading the file");

//     println!("--The file contents -- /n{content}");
// }


// * Lets introduce some better error handling for our poem too.
fn main(){
    let args : Vec<String> = env::args().collect();

    let config = Config::new(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    println!("Farmers name : {}", config.search_name);
    println!("File Name : {}", config.file_name);

    if let Err(e) = run(config){
        println!("Application Error, {}",   e);
        process::exit(1);
    }



}

fn run(config : Config) ->  Result<(), Box<dyn Error>> {
    let content =fs::read_to_string(config.file_name)?;

    println!("--With text--\n{content}");

    Ok(())

}

impl Config{
   fn new(args : &[String]) ->Result<Config, & 'static str>{
    if args.len() <3{
        return Err("Not enough arguments");
}
        let search_name = args[1].clone();
        let file_name = args[2].clone();

        Ok(Config{search_name, file_name})
    
   }
}

  

   

    // ! We separate the logic from main and use struct. Now main is for parsing the args which are in parse_config function.
     struct Config{
        search_name : String,
        file_name : String,
    }

// fn main(){
//     let args : Vec<String> = env::args().collect();

//     let config = parse_config(&args);

//     println!("Searching for: {} ", config.search_name);
//     println!("In the file : {}", config.file_name);

// }

// fn parse_config(args : &[String]) -> Config{
//     let search_name = args[1].clone();
//     let file_name = args[2].clone();

//     Config{search_name, file_name}
// }


// ! Handling Errors - We use an if statement but its extranous

// fn main(){
//     let args : Vec<String> = env::args().collect();

//     let config = Config::new(&args);

//     println!("Searching for: {} ", config.search_name);
//     println!("In the file : {}", config.file_name);

// }

// impl Config{
//     fn new(args : &[String]) -> Config{
//       if args.len()< 3{
//         println!("Not enough arguments")
//       }


//         let search_name = args[1].clone();
//         let file_name = args[2].clone();

//         Config{search_name, file_name}
//     }
// }

// ! Lets handle the errors with result. We will also use Config::build() instead of Config::new() as the latter isn't expected to have problems.

// fn main(){
//     let args : Vec<String> =  env::args().collect();

//     let config = Config::build(&args).unwrap_or_else(|err|{
//         println!("Problems parsing arguments {}", err);
//         process::exit(1);
//     });

//     println!("Searching for {}", config.search_name);
//     println!("In the file {}", config.file_name);


// }

// impl Config{
//     fn build(args : &[String]) ->Result<Config , & 'static str>{
//         if args.len() < 3{
//          return   Err("Not enough arguments")
//         }

//         let search_name = args[1].clone();
//         let file_name = args[2].clone();

//         Ok(Config{search_name, file_name})
//     }

    
// }

