use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Seek, Write},
    path::Path,
    process::{Command, ExitCode, Stdio},
    time::Duration,
};

use anyhow::{Context, Result, bail, ensure};
use reqwest::{
    StatusCode, Url,
    blocking::{Client, Response},
    header::{ETAG, IF_MATCH},
    redirect::Policy,
};
use serde::Deserialize;

const API_KEY_ENV: &str = "RPGWEAVE_API_KEY";

#[derive(Deserialize)]
struct Entity {
    name: String,
    kind: String,
    world_name: String,
    detail_url: String,
}

#[derive(Deserialize)]
struct EntityMarkdown {
    description: Option<String>,
    content: Option<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let api_key = env::var(API_KEY_ENV).context("Set RPGWEAVE_API_KEY to your API key")?;
    ensure!(!api_key.trim().is_empty(), "RPGWEAVE_API_KEY is empty");
    let base_url = match env::var("RPGWEAVE_API_URL") {
        Ok(url) => url,
        Err(env::VarError::NotPresent) => "https://rpgweave.com".into(),
        Err(error) => return Err(error).context("Read RPGWEAVE_API_URL"),
    };
    let base_url = Url::parse(&base_url).context("Invalid RPGWEAVE_API_URL")?;
    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .redirect(Policy::none())
        .build()?;

    let response = client
        .get(base_url.join("/api/entities/search")?)
        .bearer_auth(&api_key)
        .send()
        .context("Search RPG Weave entities")?;
    let mut entities: Vec<Entity> = check_response(response)
        .context("Search RPG Weave entities")?
        .json()
        .context("Read entity search results")?;
    if entities.is_empty() {
        println!("No entities found.");
        return Ok(());
    }
    entities.retain(|entity| !matches!(entity.kind.as_str(), "calendar" | "month" | "weekday"));
    if entities.is_empty() {
        println!("No entities with editable Markdown found.");
        return Ok(());
    }
    let Some(entity) = select_entity(&entities)? else {
        return Ok(());
    };

    let url = base_url
        .join(&entity.detail_url)
        .context("Invalid entity detail URL")?;
    ensure!(
        url.origin() == base_url.origin(),
        "Entity detail URL points outside the RPG Weave API origin"
    );
    let response = client
        .get(url.clone())
        .bearer_auth(&api_key)
        .send()
        .context("Download entity Markdown")?;
    let response = check_response(response).context("Download entity Markdown")?;
    let etag = response
        .headers()
        .get(ETAG)
        .context("Download has no ETag for a conditional save")?
        .clone();
    let markdown: EntityMarkdown = response.json().context("Read entity Markdown fields")?;
    let (field, original) = if entity.kind == "note" {
        ("content", markdown.content)
    } else {
        ("description", markdown.description)
    };
    let original = original.with_context(|| format!("Entity detail has no {field} field"))?;
    let draft_dir = tempfile::Builder::new()
        .prefix("rpgweave-")
        .tempdir()
        .context("Create a temporary draft directory")?;
    let draft_path = draft_dir.path().join("entity.md");
    fs::write(&draft_path, original.as_bytes()).context("Write entity draft")?;

    let result = (|| {
        edit_file(&draft_path)?;
        let edited =
            fs::read_to_string(&draft_path).context("Read edited entity draft as UTF-8")?;
        if edited == original {
            println!("No changes to save.");
            return Ok(());
        }

        let response = client
            .patch(url)
            .bearer_auth(api_key)
            .header(IF_MATCH, etag)
            .json(&BTreeMap::from([(field, edited)]))
            .send()
            .context("Save entity Markdown")?;
        if response.status() == StatusCode::PRECONDITION_FAILED {
            bail!("The entity changed on the server while you were editing.");
        }
        check_response(response).context("Save entity Markdown")?;
        println!("Entity saved.");
        Ok(())
    })();

    match result {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = draft_dir.keep();
            Err(error).with_context(|| format!("Draft kept at {}", draft_path.display()))
        }
    }
}

fn select_entity(entities: &[Entity]) -> Result<Option<&Entity>> {
    let mut candidates = tempfile::tempfile().context("Create the fzf input file")?;
    for (index, entity) in entities.iter().enumerate() {
        let label = format!("{}  [{}]  {}", entity.name, entity.kind, entity.world_name)
            .replace(char::is_control, " ");
        write!(candidates, "{index}\t{label}\0").context("Write fzf candidates")?;
    }
    candidates.rewind().context("Rewind fzf input")?;

    let selection = Command::new("fzf")
        .args([
            "--read0",
            "--print0",
            "--no-multi",
            "--delimiter=\t",
            "--with-nth=2..",
            "--prompt=Entity> ",
        ])
        .env_remove("FZF_DEFAULT_OPTS")
        .env_remove("FZF_DEFAULT_OPTS_FILE")
        .env_remove(API_KEY_ENV)
        .stdin(Stdio::from(candidates))
        .stderr(Stdio::inherit())
        .output()
        .context("Launch fzf (install it and make sure it's on PATH)")?;
    match selection.status.code() {
        Some(0) => {
            let row = std::str::from_utf8(&selection.stdout).context("Read fzf selection")?;
            let (index, _) = row.split_once('\t').context("Invalid fzf selection")?;
            let entity = entities
                .get(index.parse::<usize>().context("Invalid fzf row index")?)
                .context("fzf row index out of range")?;
            Ok(Some(entity))
        }
        Some(1 | 130) => Ok(None),
        _ => bail!("fzf exited with {}", selection.status),
    }
}

fn edit_file(path: &Path) -> Result<()> {
    let editor = env::var("EDITOR").context("Set EDITOR to an editor that waits for the file")?;
    let args = shell_words::split(&editor).context("Parse EDITOR command")?;
    let (program, args) = args.split_first().context("EDITOR is empty")?;
    let status = Command::new(program)
        .args(args)
        .arg(path)
        .env_remove(API_KEY_ENV)
        .status()
        .with_context(|| format!("Launch editor {program}"))?;
    ensure!(status.success(), "Editor exited with {status}");
    Ok(())
}

fn check_response(response: Response) -> Result<Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }

    let mut body = Vec::new();
    if response.take(1024).read_to_end(&mut body).is_ok() && !body.is_empty() {
        bail!("HTTP {status}: {:?}", String::from_utf8_lossy(&body).trim());
    }
    bail!("HTTP {status}");
}
