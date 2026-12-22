use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// Protect files, folders and messages, and sign them. Everything stays on this computer.
///
/// Protecting hides the content from everyone without the password or key file. Signing hides
/// nothing: it proves who made something and that nobody changed it.
#[derive(Debug, Parser)]
#[command(name = "arke", version)]
pub struct Arguments {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Protect a file, a folder or, with "-", a message you type
    Protect(Protect),
    /// Open something that was protected. Use "-" to paste a message
    Open(Open),
    /// Make a key file, or show its lock
    #[command(subcommand)]
    Key(Key),
    /// Make a signing key, or show its public half
    #[command(subcommand)]
    SigningKey(Key),
    /// Sign a file. It stays readable for everyone
    Sign(Sign),
    /// Check who signed a file and that nobody changed it
    Check(Check),
    /// Suggest a strong password
    Password,
}

#[derive(Debug, Args)]
pub struct Protect {
    /// The file or folder. It is not changed or deleted
    pub path: PathBuf,
    /// Where to put the result [default: the same name with .age]
    #[arg(short, long)]
    pub output: Option<PathBuf>,
    /// Protect it for the owner of this lock instead of with a password. Repeat for more people,
    /// or for your own spare key file
    #[arg(short, long, value_name = "FILE")]
    pub lock: Vec<PathBuf>,
    /// How hard guessing the password is made. "stronger" needs 1 GB of memory to open
    #[arg(long, value_enum, default_value_t, conflicts_with = "lock")]
    pub effort: Effort,
    #[command(flatten)]
    pub password: PasswordSource,
}

#[derive(Debug, Args)]
pub struct Open {
    /// The protected file
    pub path: PathBuf,
    /// Where to put the content [default: the same name without .age]
    #[arg(short, long)]
    pub output: Option<PathBuf>,
    /// Your key file, when it was protected with your lock
    #[arg(short, long, value_name = "FILE")]
    pub key: Option<PathBuf>,
    #[command(flatten)]
    pub password: PasswordSource,
}

#[derive(Debug, Subcommand)]
pub enum Key {
    /// Make a new one, and a second file with ".pub" at the end to share with others
    New {
        /// The file to make. Keep it secret and keep a copy
        path: PathBuf,
        /// Save it without a password. Whoever finds the file can use it
        #[arg(long, conflicts_with = "password_file")]
        no_password: bool,
        #[command(flatten)]
        password: PasswordSource,
    },
    /// Show the part to share, and digits to compare with others
    Show {
        path: PathBuf,
        #[command(flatten)]
        password: PasswordSource,
    },
}

#[derive(Debug, Args)]
pub struct Sign {
    pub path: PathBuf,
    /// Your signing key
    #[arg(short, long, value_name = "FILE")]
    pub key: PathBuf,
    /// One line that is signed too, such as a date
    #[arg(long, default_value = "")]
    pub note: String,
    #[command(flatten)]
    pub password: PasswordSource,
}

#[derive(Debug, Args)]
pub struct Check {
    pub path: PathBuf,
    /// The public signing key of the person who should have signed it
    #[arg(short, long, value_name = "FILE")]
    pub signer: PathBuf,
    /// The signature [default: the same name with .minisig]
    #[arg(long, value_name = "FILE")]
    pub signature: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct PasswordSource {
    /// Read the password from the first line of a file instead of asking, for scripts
    #[arg(long, value_name = "FILE")]
    pub password_file: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub enum Effort {
    Faster,
    #[default]
    Balanced,
    Stronger,
}

impl From<Effort> for arke::Effort {
    fn from(effort: Effort) -> Self {
        match effort {
            Effort::Faster => Self::Faster,
            Effort::Balanced => Self::Balanced,
            Effort::Stronger => Self::Stronger,
        }
    }
}
