use crate::{
    auth::hash_password,
    config::Config,
    error::{AppError, AppResult},
    pool::create_pool,
    repository::create_user,
};

use clap::{Parser, Subcommand};
use std::io::{self, Write};

#[derive(Debug, Parser)]
#[command(
    name = "vitorcurado-server",
    version,
    about = "Administrative CLI for Vitor Curado's website"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Create a new resource
    Create {
        #[command(subcommand)]
        command: CreateCommands,
    },
}

#[derive(Debug, Subcommand)]
pub enum CreateCommands {
    /// Create an administrator account
    Admin {
        #[arg(long)]
        email: String,
    },
}

pub async fn run(command: Commands) -> AppResult<()> {
    match command {
        Commands::Create { command } => match command {
            CreateCommands::Admin { email } => create_admin(&email).await,
        },
    }
}

async fn create_admin(email: &str) -> AppResult<()> {
    let email = email.trim();

    if email.is_empty() {
        return Err(AppError::BadRequest("Email cannot be empty.".to_string()));
    }

    println!("\nCreating administrator account.\n");

    // Collect username
    print!("Username: ");
    io::stdout().flush()?;

    let mut username = String::new();
    io::stdin().read_line(&mut username)?;

    let username = username.trim();

    if username.is_empty() {
        return Err(AppError::BadRequest(
            "Username cannot be empty.".to_string(),
        ));
    }

    // Collect password
    let password = rpassword::prompt_password("Password: ")?;

    if password.is_empty() {
        return Err(AppError::BadRequest(
            "Password cannot be empty.".to_string(),
        ));
    }

    let confirmation = rpassword::prompt_password("Confirm password: ")?;

    if password != confirmation {
        return Err(AppError::BadRequest("Passwords do not match.".to_string()));
    }

    // Hash password
    let password_hash = hash_password(&password)
        .map_err(|_| AppError::BadRequest("Failed to hash password.".to_string()))?;

    // Initialize database
    let config = Config::from_env()?;
    let pool = create_pool(&config).await?;

    // Create administrator
    match create_user(&pool, username, email, &password_hash).await {
        Ok(user) => {
            println!("\n✓ Administrator created successfully!");
            println!("  Username: {}", user.username);
            println!("  Email:    {}", user.email);
            println!("  ID:       {}", user.id);
        }

        Err(error)
            if error
                .as_database_error()
                .is_some_and(|e| e.is_unique_violation()) =>
        {
            return Err(AppError::BadRequest(
                "A user with that username or email already exists.".to_string(),
            ));
        }

        Err(error) => return Err(error.into()),
    }

    pool.close().await;

    Ok(())
}
