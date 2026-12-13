use std::{fs, path::Path, sync::Arc};

use anyhow::{Context, Result};
use numerals::roman::Roman;
use reqwest::{blocking::Client, cookie::Jar};

pub fn read_or_fetch(year: u16, day: u32, inputs_dir: &Path) -> Result<String> {
    let fname = inputs_dir.join(format!("{:x}", Roman::from(day as i16)));
    if let Ok(input) = read_file(&fname) {
        return Ok(input);
    }
    let input = fetch(&format!("https://adventofcode.com/{year}/day/{day}/input"))?;
    fs::create_dir_all(inputs_dir)?;
    fs::write(&fname, &input)?;
    Ok(input)
}

pub fn read_file(fname: &Path) -> Result<String> {
    Ok(fs::read_to_string(fname)?)
}

fn fetch(url: &str) -> Result<String> {
    dotenvy::dotenv().ok();
    let session = std::env::var("AOC_SESSION")
        .context("AOC_SESSION is not set, add it to .env to fetch inputs")?;
    let jar = Jar::default();
    let url_parsed = url.parse()?;
    jar.add_cookie_str(&format!("session={session}"), &url_parsed);
    let client = Client::builder()
        .cookie_store(true)
        .cookie_provider(Arc::new(jar))
        .user_agent("duni-k")
        .build()?;

    Ok(client.get(url_parsed).send()?.error_for_status()?.text()?)
}
