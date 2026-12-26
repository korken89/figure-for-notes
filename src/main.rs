use anyhow::{Context, anyhow};
use clap::Parser;
use std::{
    fmt::Display,
    fs,
    path::{Path, PathBuf},
    str::FromStr,
};

#[derive(Clone)]
struct FigureName(String);

impl FromStr for FigureName {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let allow = ['_', '-', ' '];
        for c in s.chars() {
            if !c.is_ascii_alphanumeric() && !allow.contains(&c) {
                return Err(anyhow!(
                    "Figure name contains illegal characters, use only alphanumerics and -_"
                ));
            }
        }

        if s.trim().is_empty() {
            return Err(anyhow!("No figure name"));
        }

        Ok(Self(s.to_owned()))
    }
}

impl Display for FigureName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Inbox directory.
    #[arg(short, long, env = "FIG_INBOX")]
    inbox: PathBuf,

    /// Name of the file when moved to `assets`.
    #[arg()]
    output_name: FigureName,
}

fn main() -> anyhow::Result<()> {
    let Cli { inbox, output_name } = Cli::parse();

    if !inbox.is_dir() {
        return Err(anyhow!("FIG_INBOX is not a folder"));
    }

    let dest = import(&inbox, &output_name)?;
    println!("![{output_name}](<{dest}>)");

    Ok(())
}

fn import(inbox: &Path, output_name: &FigureName) -> anyhow::Result<String> {
    let source = fs::read_dir(inbox)?
        .filter(|fd| {
            fd.as_ref().ok().is_some_and(|f| {
                f.path()
                    .extension()
                    .map(|e| e.to_ascii_lowercase())
                    .is_some_and(|ext| {
                        ext == "svg" || ext == "png" || ext == "jpeg" || ext == "jpg"
                    })
            })
        })
        .filter_map(|fd| fd.ok())
        .max_by_key(|f| f.metadata().and_then(|f| f.modified()).ok())
        .context("No file in inbox")?;

    let dest = format!(
        "assets/{output_name}.{}",
        source
            .path()
            .extension()
            .unwrap()
            .to_string_lossy()
            .to_lowercase()
    );

    fs::create_dir_all("assets").context("unable to create assets directory")?;
    if inbox.canonicalize()? == Path::new("assets").canonicalize()? {
        return Err(anyhow!("inbox and assets are the same directory (!?)"));
    }

    fs::copy(source.path(), &dest).context("unable to copy file")?;
    fs::remove_file(source.path()).context("unable to remove file")?;

    Ok(dest)
}
