# Splid 💸

**Splid** is a Rust-based CLI application inspired by Splitwise, designed to track group expenses and calculate balances. This project is my first full project in Rust and represents a complete learning and building experience over the last 3 days. 🚀

---

## Overview 📝

Splid allows you to:

- ➕ Add and remove users from a group
- 💰 Add expenses for individual users
- 📊 Calculate balances for all users
- 🔄 See who owes whom
- 📋 Show a summary of total expenses
- 💾 Persist all data in a JSON file (`group.json`)

It is a fully self-built project using Rust. I used ChatGPT **only for debugging help** and guidance on which functions a full-featured expense-splitting app like Splitwise would require. 🤖

---

## Features ✨

1. ➕ **AddUser** – Add a new user to the group  
2. 💵 **AddExpense** – Record an expense for a specific user  
3. 📊 **Calculate** – Calculate total expenses and balances per user  
4. 📋 **ListUsers** – Show all users in the group  
5. ❌ **RemoveUser** – Remove a user from the group  
6. 🧾 **ShowSummary** – Show a summary of total expenses per user  
7. 🔄 **WhoOwesWho** – Show how much each user owes or should receive  

---

## Tech Stack 🛠️

- 🦀 **Rust** – for core application logic  
- 📦 **Clap** – for building CLI commands  
- 🔧 **Serde** – for JSON serialization/deserialization  
- 💾 **JSON File Storage** – for persisting group data  

---

## Usage 🚀

Run the project using Cargo:

```bash
cargo run -- <COMMAND> [ARGS]
