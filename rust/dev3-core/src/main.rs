use dev3_core::BigramModel;
use std::{env, fs, path::Path, process};

fn usage() {
    eprintln!("DEV 3.0 tiny language-model baseline\n\nCommands:\n  dev3 train <corpus.txt> <model.dev3>\n  dev3 generate <model.dev3> <prompt> [max_tokens]");
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("train") if args.len() == 4 => {
            let text = fs::read_to_string(&args[2])?;
            if text.trim().is_empty() {
                return Err("training corpus is empty".into());
            }
            let mut model = BigramModel::default();
            model.train_text(&text);
            model.save(Path::new(&args[3]))?;
            println!("Trained DEV 3.0 bigram baseline.");
            println!("UTF-8 corpus bytes: {}", text.len());
            println!("Observed transitions: {}", model.observed_transitions());
            println!("Checkpoint: {}", args[3]);
            Ok(())
        }
        Some("generate") if args.len() >= 4 && args.len() <= 5 => {
            let model = BigramModel::load(Path::new(&args[2]))?;
            let max_tokens = args.get(4).map(|s| s.parse()).transpose()?.unwrap_or(120);
            println!("{}{}", args[3], model.generate(&args[3], max_tokens));
            Ok(())
        }
        _ => {
            usage();
            Err("invalid command or arguments".into())
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        process::exit(1);
    }
}
