use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufReader, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use arke::{
    ExposeSecret, KeyFile, Lock, Needed, Password, Protection, Secret, SigningKey, VerifyingKey,
};

use crate::arguments::{Check, Command, Key, Open, PasswordSource, Protect, Sign};
use crate::error::{Error, Result};
use crate::secrets::{read_key, write_new};

const MESSAGE: &str = "-";

pub fn run(command: Command) -> Result<()> {
    match command {
        Command::Protect(arguments) => protect(&arguments),
        Command::Open(arguments) => open(&arguments),
        Command::Key(key) => key_file(key),
        Command::SigningKey(key) => signing_key(key),
        Command::Sign(arguments) => sign(&arguments),
        Command::Check(arguments) => check(&arguments),
        Command::Password => print(Password::generate().expose()),
    }
}

fn protect(arguments: &Protect) -> Result<()> {
    let protection = if arguments.lock.is_empty() {
        Protection::Password {
            password: arguments.password.new_password()?,
            effort: arguments.effort.into(),
        }
    } else {
        let locks: Result<Vec<Lock>> = arguments
            .lock
            .iter()
            .map(|path| Ok(read(path)?.parse()?))
            .collect();
        Protection::Locks(locks?)
    };
    if arguments.path == Path::new(MESSAGE) {
        let message = read_message("Type the message, then press Ctrl+D on an empty line.")?;
        return deliver(
            &arke::protect_text(&message, &protection)?,
            arguments.output.as_deref(),
        );
    }

    let output = match &arguments.output {
        Some(output) => output.clone(),
        None => extend(&arguments.path, ".age"),
    };
    let report = arke_files::protect_path(&arguments.path, &output, &protection)?;
    for path in &report.skipped {
        tell(&format!(
            "Left out, because it is a link or special file: {}",
            path.display()
        ))?;
    }
    tell(&format!(
        "Protected {} file(s) in {}. Open it once to check before you delete the original.",
        report.files,
        output.display()
    ))
}

fn open(arguments: &Open) -> Result<()> {
    if arguments.path == Path::new(MESSAGE) {
        let message = read_message("Paste the message, then press Ctrl+D on an empty line.")?;
        let secret = secret(arguments, || arke::needed_text(&message))?;
        return deliver(
            &arke::open_text(&message, &secret)?,
            arguments.output.as_deref(),
        );
    }

    let output = match &arguments.output {
        Some(output) => output.clone(),
        None if arguments.path.extension().is_some_and(|name| name == "age") => {
            arguments.path.with_extension("")
        }
        None => return Err(Error::OutputNeeded),
    };
    let secret = secret(arguments, || arke::needed(File::open(&arguments.path)?))?;
    arke_files::open_path(&arguments.path, &output, &secret)?;
    tell(&format!("Opened into {}", output.display()))
}

fn secret(arguments: &Open, needed: impl FnOnce() -> arke::Result<Needed>) -> Result<Secret> {
    match (needed()?, &arguments.key) {
        (Needed::Password, _) => Ok(arguments.password.existing("Password: ")?.into()),
        (Needed::KeyFile, Some(path)) => {
            Ok(read_key(path, &arguments.password, KeyFile::parse)?.into())
        }
        (Needed::KeyFile, None) => Err(arke::Error::KeyFileNeeded.into()),
    }
}

fn key_file(command: Key) -> Result<()> {
    match command {
        Key::New {
            path,
            no_password,
            password,
        } => {
            let key = KeyFile::generate();
            save(
                &path,
                key.export(new_password(no_password, &password)?.as_ref())?
                    .expose_secret(),
                &key.lock().to_string(),
            )
        }
        Key::Show { path, password } => {
            let lock = read_key(&path, &password, KeyFile::parse)?.lock();
            show(&lock.to_string(), &lock.check_code())
        }
    }
}

fn signing_key(command: Key) -> Result<()> {
    match command {
        Key::New {
            path,
            no_password,
            password,
        } => {
            let key = SigningKey::generate();
            save(
                &path,
                key.export(new_password(no_password, &password)?.as_ref())?
                    .expose_secret(),
                &key.verifying_key()?.to_string(),
            )
        }
        Key::Show { path, password } => {
            let key = read_key(&path, &password, SigningKey::parse)?.verifying_key()?;
            show(&key.to_string(), &key.check_code())
        }
    }
}

fn sign(arguments: &Sign) -> Result<()> {
    let key = read_key(&arguments.key, &arguments.password, SigningKey::parse)?;
    let signature = arke::sign(open_file(&arguments.path)?, &key, &arguments.note)?;
    let output = extend(&arguments.path, ".minisig");
    write_new(&output, &signature)?;
    tell(&format!(
        "Signed. Send {} along with the file, which stays readable for everyone.",
        output.display()
    ))
}

fn check(arguments: &Check) -> Result<()> {
    let signer: VerifyingKey = read(&arguments.signer)?.parse()?;
    let signature = match &arguments.signature {
        Some(path) => read(path)?,
        None => read(&extend(&arguments.path, ".minisig"))?,
    };
    let note = arke::check(open_file(&arguments.path)?, &signature, &signer)?;
    tell("The signature is right: this signer signed exactly this content.")?;
    if note.is_empty() {
        Ok(())
    } else {
        tell(&format!("Their note: {}", printable(&note)))
    }
}

fn new_password(no_password: bool, source: &PasswordSource) -> Result<Option<Password>> {
    if no_password {
        Ok(None)
    } else {
        source.new_password().map(Some)
    }
}

/// The public half goes first: when its name is taken, no secret is written.
fn save(path: &Path, secret: &str, public: &str) -> Result<()> {
    let shared = extend(path, ".pub");
    write_new(&shared, &format!("{public}\n"))?;
    if let Err(error) = write_new(path, secret) {
        fs::remove_file(&shared).map_err(Error::at(&shared))?;
        return Err(error);
    }
    tell(&format!(
        "Keep {} secret and keep a copy somewhere safe. Share {} with others.",
        path.display(),
        shared.display()
    ))
}

fn show(public: &str, check_code: &str) -> Result<()> {
    print(public)?;
    tell(&format!("Digits to compare: {check_code}"))
}

/// Adds to the whole name, so `photo.jpg` becomes `photo.jpg.age`.
fn extend(path: &Path, suffix: &str) -> PathBuf {
    // Collecting the parts drops a slash at the end of a folder's name.
    let mut name = OsString::from(path.components().collect::<PathBuf>());
    name.push(suffix);
    name.into()
}

fn open_file(path: &Path) -> Result<BufReader<File>> {
    File::open(path)
        .map(BufReader::new)
        .map_err(Error::at(path))
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(Error::at(path))
}

fn read_message(hint: &str) -> Result<String> {
    if io::stdin().is_terminal() {
        tell(hint)?;
    }
    let mut message = String::new();
    io::stdin().read_to_string(&mut message)?;
    Ok(message)
}

fn deliver(text: &str, output: Option<&Path>) -> Result<()> {
    match output {
        Some(path) => write_new(path, text),
        None if io::stdout().is_terminal() => {
            Ok(io::stdout().write_all(printable(text).as_bytes())?)
        }
        None => Ok(io::stdout().write_all(text.as_bytes())?),
    }
}

/// A message from somebody else must not control the terminal, for example to hide a part of it.
fn printable(text: &str) -> String {
    text.chars()
        .map(|letter| match letter {
            '\n' | '\t' => letter,
            _ if letter.is_control() => char::REPLACEMENT_CHARACTER,
            _ => letter,
        })
        .collect()
}

fn print(text: &str) -> Result<()> {
    Ok(writeln!(io::stdout(), "{text}")?)
}

fn tell(text: &str) -> Result<()> {
    Ok(writeln!(io::stderr(), "{text}")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_cannot_control_the_terminal() {
        assert_eq!(
            printable("a\u{1b}[2J\r\nb\t\u{9b}é"),
            "a\u{fffd}[2J\u{fffd}\nb\t\u{fffd}é"
        );
    }

    #[test]
    fn names_are_extended_as_a_whole() {
        assert_eq!(
            extend(Path::new("a/photo.jpg"), ".age"),
            Path::new("a/photo.jpg.age")
        );
        assert_eq!(extend(Path::new("trip/"), ".age"), Path::new("trip.age"));
    }
}
