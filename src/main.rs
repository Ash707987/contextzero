mod mcp;
mod syntax;
use anyhow::{ensure, Context, Result};
use clap::Parser;
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io::{self, BufRead, Read, Write},
    path::PathBuf,
};
#[derive(Parser)]
#[command(version, about = "Condense logs on stdin or outline source code")]
struct Args {
    #[arg(long, default_value_t = 80)]
    lines: usize,
    #[arg(long)]
    code: Option<String>,
    #[arg(long)]
    save: Option<PathBuf>,
    #[arg(long)]
    search: Option<String>,
    #[arg(long)]
    stats: bool,
    #[arg(long)]
    tokens: bool,
    #[arg(long)]
    mcp: bool,
    #[arg(long)]
    json: bool,
}
fn reduce(src: &str, n: usize) -> String {
    let ansi = regex::Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]").unwrap();
    let cleaned = ansi.replace_all(src, "");
    let mut counts = HashMap::new();
    let mut rows = Vec::new();
    for line in cleaned.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
        let n = counts.entry(line).or_insert(0usize);
        if *n == 0 {
            rows.push(line)
        }
        *n += 1;
    }
    let mut idx: Vec<_> = (0..rows.len()).collect();
    let errors =
        regex::Regex::new("(?i)error|fail|exception|panic|fatal|traceback|denied").unwrap();
    idx.sort_by_cached_key(|&i| (!errors.is_match(rows[i]), i.min(rows.len() - 1 - i)));
    idx.truncate(n);
    idx.sort_unstable();
    idx.into_iter()
        .map(|i| {
            let l = rows[i];
            let c = counts[l];
            if c > 1 {
                format!("[x{c}] {l}")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn main() -> Result<()> {
    let a = Args::parse();
    if a.mcp {
        return mcp::serve();
    }
    ensure!(a.lines > 0, "positive --lines required");
    if let Some(q) = a.search {
        let path = a.save.context("use --save PATH with --search")?;
        for l in io::BufReader::new(File::open(path)?).lines() {
            let l = l?;
            let obj: serde_json::Value = serde_json::from_str(&l)?;
            for row in obj["raw"]
                .as_str()
                .unwrap_or("")
                .lines()
                .filter(|s| s.contains(&q))
            {
                println!("{}", serde_json::to_string(row)?);
            }
        }
        return Ok(());
    }
    let mut src = String::new();
    io::stdin()
        .take(64 * 1024 * 1024 + 1)
        .read_to_string(&mut src)?;
    ensure!(src.len() <= 64 * 1024 * 1024, "input exceeds 64 MiB");
    let out = if let Some(lang) = a.code {
        syntax::outline(&lang, &src)
            .context("unsupported extension")?
            .lines()
            .take(a.lines)
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        reduce(&src, a.lines)
    };
    let mut stats = serde_json::json!({"input_bytes":src.len(),"output_bytes":out.len(),"saved_bytes":src.len() as i64-out.len() as i64});
    if a.tokens {
        let enc = tiktoken_rs::cl100k_base()?;
        stats["input_cl100k"] = enc.encode_ordinary(&src).len().into();
        stats["output_cl100k"] = enc.encode_ordinary(&out).len().into();
    }
    if let Some(path) = a.save {
        let mut opts = OpenOptions::new();
        opts.append(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        writeln!(
            opts.open(path)?,
            "{}",
            serde_json::json!({"raw":src,"stats":stats})
        )?;
    }
    if a.stats || (a.tokens && !a.json) {
        eprintln!("{stats}")
    }
    if a.json {
        println!("{}", serde_json::json!({"text":out,"stats":stats}))
    } else {
        println!("{out}")
    }
    Ok(())
}
#[test]
fn retains_error() {
    assert_eq!(reduce("start\nrun\nERROR: bad\nrun\nend", 1), "ERROR: bad")
}
#[test]
fn repeats() {
    assert_eq!(reduce("ok\nok\nok", 8), "[x3] ok")
}
