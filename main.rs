// our entry point

use clap::{Parser, Subcommand};
mod logic;
use logic::{User, Group};
use std::fs;

/// CLI
#[derive(Parser, Debug)]
#[command(name = "expense-tracker", version, about = "Track your expenses", long_about = None)]

struct CLI {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]

enum Commands{
    #[command(name ="AddUser")]
    AddUser { name: String},

    #[command(name ="AddExpense")]
    AddExpense { name: String,amount: u32},

    #[command( name ="Calculate")]
    Calculate,

    #[command(name ="ListUsers")]
    ListUsers,

    #[command(name ="RemoveUser")]
    RemoveUser { name: String},

    #[command(name ="ShowSummary")]
    ShowSummary,

    #[command(name ="WhoOwesWho")]
    WhoOwesWho,

}

fn main(){
    let cli=CLI::parse();

    // load or create a group

    let mut group = Group::load_from_file("group.json");

    match cli.command {
        Commands::AddUser { name } => {
            group.add_user(name);
        }
        Commands::AddExpense { name , amount } => {
            group.add_expense(name, amount);
        }
        Commands::Calculate => {
            group.calculate_balances();
        }
        Commands::RemoveUser { name } => {
            group.remove_user(&name);
        }
        Commands::ListUsers => {
            group.list_users();
        }
        Commands::ShowSummary => {
            group.show_summary();
        }
        Commands::WhoOwesWho =>{
            group.who_owes_who();
        }
    }

    // save group aftert any type of above cahnges

    group.save_to_file("group.json");
}
