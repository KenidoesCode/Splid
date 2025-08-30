// this file contains the core expense-splitting logic

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::fs;

/// Struct of a user consists of Name and Expenses
#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    pub expenses: Vec<u32>,
}

/// Structure of the Group
#[derive(Debug, Serialize, Deserialize)]
pub struct Group {
    pub users: HashMap<String, User>,
}

impl Group {
    // to create a new empty group
    pub fn new() -> Self {
        Group {
            users: HashMap::new(),
        }
    }

    // to add user to the group
    pub fn add_user(&mut self, name: String){
        if self.users.contains_key(&name){
            println!("User {} already exists!",name);
        }else{
            self.users.insert(name.clone(),User { name, expenses: vec![] });
            println!("User Added.");
        }
    }

    //to add the amount of expense of user
    pub fn add_expense(&mut self,name: String , amount: u32){
        if let Some(user) = self.users.get_mut(&name){
            user.expenses.push(amount);
        } // we are doing pattern matching here to check if user is found
        else{
            println!("User not Found!");
        }
    }

    // to calculate balance of each
    pub fn calculate_balances(&self) {
        let total: u32 = self.users.values().flat_map(|u| u.expenses.iter()).sum();
        let count = self.users.len();

        if(count == 0){
            println!("No user is available to calculate expenses");
            return;
        }

        let share= total as f32 / count as f32;

        println!("Total expenses:{}",total);
        println!("Each person should pay: {:.2}",share);

        for user in self.users.values(){
            let paid: u32 = user.expenses.iter().sum();
            let balance = paid as f32 - share;
            println!("{} => Balance: {:.2}",user.name,balance);
        }
    }

    //To save a file 
    pub fn save_to_file(&self,filename: &str) {
        let json= serde_json::to_string_pretty(&self).expect("Unable to Serialize");
        fs::write(filename,json).expect("Unable to write file");
    }

    // to load from a file
    pub fn load_from_file(filename: &str) -> Group{
        if let Ok(data) = fs::read_to_string(filename){
            serde_json::from_str(&data).unwrap_or_else(|_| Group::new())
        }else{
            Group::new()
        }
    }

    // to list all users in the group
    pub fn list_users(&self){
        if self.users.is_empty(){
            println!("No users in the group!");
        }else{
            println!("Users in the group are : ");
            for user in self.users.values(){
                println!(" - {}",user.name);
            }
        }
    }

    // to remove a User
    pub fn remove_user(&mut self,name: &str){
        if self.users.remove(name).is_some(){
            println!("User {} is Removed!",name);
        }else{
            println!("User {} is not found!",name);
        }
    }

    // to show summary
    pub fn show_summary(&self){
        println!("Expense Summary :- ");
        for user in self.users.values(){
            let total_paid: u32 = user.expenses.iter().sum();
            println!("{} has paid a total of {} Tokens",user.name,total_paid);
        }
    }

    // to show who owes who how much
    pub fn who_owes_who(&self){
        let total: u32 = self.users.values().flat_map(|u| u.expenses.iter()).sum();
        let count = self.users.len();

        if count == 0 {
            println!("No users to calculate Balances");
            return;
        }

        let share = total as f32 / count as f32;

        for user in self.users.values(){
            let paid: u32 = user.expenses.iter().sum();
            let balance = paid as f32 - share;

            if balance < 0.0 {
                println!("{} owes {:.2} tokens", user.name, -balance);
            } else if balance > 0.0 {
                println!("{} should receive {:.2} tokens", user.name, balance);
            } else {
                println!("{} is settled", user.name);
            }
        }
    }
}
