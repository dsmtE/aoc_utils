use clap::Parser;
use super::date::{AocDate, AocDateError, Day};


#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct AdventOfCodeArgs {
    #[clap(subcommand)]
    command: AdventOfCodeCommand,

    #[clap(short, long)]
    day: Option<Day>,
}

impl AdventOfCodeArgs {
    fn get_aoc_date(&self) -> Result<AocDate, AocDateError> {
        AocDate::new(self.day, None)
    }
}

#[derive(clap::Subcommand, Debug, Clone)]
enum AdventOfCodeCommand {
    Read,
    Calendar {
        #[clap(long, short = 'e', action = clap::ArgAction::SetTrue)]
        edit_readme: bool,
        #[clap(long, short = 'd')]
        day: Option<Day>,
    },
    Download {
        #[clap(long, short = 'o', action = clap::ArgAction::SetTrue)]
        overwrite: bool,
    },
    Template {
        #[clap(long, short = 'd', action = clap::ArgAction::SetTrue)]
        download_input: bool,
        #[clap(long, short = 'o', action = clap::ArgAction::SetTrue)]
        overwrite: bool,
    },
    Solve {
        // part: u8,
        // submit_part: Option<u8>,
        #[clap(long, short = 'r', action = clap::ArgAction::SetTrue)]
        release: bool,
    }
}

pub fn run(template: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let args = AdventOfCodeArgs::parse();

    if  cfg!(debug_assertions) {
        println!("{:?}", args);
    }

    let date = args.get_aoc_date()?;

    match args.command {
        AdventOfCodeCommand::Read => {
            super::read(&date)?;
        },
        AdventOfCodeCommand::Download { overwrite } => {
            super::download(&date, overwrite)?;
        },
        AdventOfCodeCommand::Calendar {edit_readme, day} => {
            super::calendar(&date, edit_readme, day)?;
        },
        AdventOfCodeCommand::Template { download_input, overwrite} => {
            super::template(&date, template, download_input, overwrite);
        },
        AdventOfCodeCommand::Solve { release } => {
            super::solve(&date, release);
        }
    }

    Ok(())
}
