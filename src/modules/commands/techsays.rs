use crate::log::{LogLevel, Logger};
use crate::modules::commands::basic::BasicCommand;

pub struct TechSay {
    logger: Logger,

}

impl TechSay {
    pub fn new(logger: Logger) -> Self {
        TechSay { logger }
    }
}

impl BasicCommand for TechSay {
    fn execute(&self, args: Vec<String>) {
        let border = "-".repeat(args.join(" ").len() + 4);
        println!(" {}", border);
        println!("|  {}  |", args.join(" "));
        println!(" {}", border);
        println!("       \\         _ _ _ _ _ _ _ _ _ ");
        println!("        \\      /|  _ _ _ _ _ _ _  |\\");
        println!("         \\    / | |_ _ _ _ _ _ _| | \\");
        println!("          \\  /  |_ _ _ _ _ _ _ _ _|  \\");
        println!("            _| / _ _ _ _ _ _ _ _ _ _\\ |_");
        println!("          / | | |  /   \\-----/   \\  | | |\\");
        println!("          | | | | |     |---|     | | | | |");
        println!("          | | | |  \\ _ /  _  \\ _ /  | | | |");
        println!("          | | | |_ _ _ _ / \\ _ _ _ _| | | |");
        println!("          | | |          \\ /          | | |");
        println!("          | | |          / \\          | | |");
        println!("           \\|_|          | |          |_|/");
        println!("              |     _    | |    _     |");
        println!("              \\   / _ \\  | |  / _ \\   /");
        println!("               \\_| |_| | _ _ | |_| |_/");
        println!("                  \\ _ /       \\ _ /");
        let joined_message = args.join(" ");
        self.logger.log(LogLevel::Info, &joined_message, "techsay");
    }

    fn help(&self) -> String {
        "Displays a message in a tech-themed ASCII art style.".to_string()
    }
}
