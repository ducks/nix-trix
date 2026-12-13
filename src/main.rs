use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use nix_trix::{
    catalogue,
    config::Config,
    db::{self, Filter},
    web,
};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    version,
    about = "Declarative mischief. The good bits of Nix, collected."
)]
struct Args {
    #[arg(long, default_value = "config/site.toml", global = true)]
    config: PathBuf,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    Serve,
    Export {
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        evidence: Option<PathBuf>,
    },
    Reindex,
    Search {
        query: String,
    },
    Show {
        slug: String,
    },
    Random,
    Latest,
    CheckContent,
    Review,
    ReviewSet {
        id: i64,
        #[arg(value_parser=["approved","rejected","pending"])]
        status: String,
    },
    ImportValidation {
        slug: String,
        file: PathBuf,
    },
}
#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let config = Config::load(&args.config)?;
    if matches!(args.command, Command::CheckContent) {
        println!(
            "{} valid recipes",
            catalogue::load(std::path::Path::new(&config.content))?.len()
        );
        return Ok(());
    }
    if let Command::Export {
        ref output,
        ref evidence,
    } = args.command
    {
        let count = nix_trix::export::export(&config, output, evidence.as_deref()).await?;
        println!("Exported {count} recipes to {}", output.display());
        return Ok(());
    }
    let mut c = db::open(std::path::Path::new(&config.database))?;
    match args.command {
        Command::Serve | Command::Reindex => {
            let recipes = catalogue::load(std::path::Path::new(&config.content))?;
            db::reindex(&mut c, &recipes)?;
            if matches!(args.command, Command::Reindex) {
                println!("Indexed {} recipes", recipes.len());
                return Ok(());
            }
            let listener = tokio::net::TcpListener::bind(&config.bind).await?;
            eprintln!(
                "{} listening on {} ({} recipes)",
                config.name,
                listener.local_addr()?,
                recipes.len()
            );
            axum::serve(listener, web::router(web::App::new(config, c)))
                .with_graceful_shutdown(shutdown())
                .await?;
        }
        Command::Search { query } => {
            for r in db::search(
                &c,
                &Filter {
                    q: query,
                    ..Default::default()
                },
            )? {
                println!("{}\t{}", r.meta.slug, r.meta.title)
            }
        }
        Command::Latest => {
            for r in db::search(
                &c,
                &Filter {
                    sort: "latest".into(),
                    ..Default::default()
                },
            )?
            .iter()
            .take(10)
            {
                println!("{}\t{}", r.meta.slug, r.meta.title)
            }
        }
        Command::Show { slug } => {
            let Some(r) = db::get(&c, &slug)? else {
                bail!("unknown recipe")
            };
            println!(
                "# {}\n\n{}\n\n{}\n\n{}\n\nSources: {}",
                r.meta.title,
                db::status(&r, &db::history(&c, &slug)?, config.stale_days),
                r.markdown,
                r.example,
                r.meta.source_urls.join(", ")
            );
        }
        Command::Random => {
            let slug: String = c.query_row(
                "SELECT slug FROM recipes ORDER BY random() LIMIT 1",
                [],
                |r| r.get(0),
            )?;
            println!("{slug}");
        }
        Command::Review => {
            let mut s = c.prepare("SELECT id,status,title,url FROM candidates ORDER BY id DESC")?;
            for row in s.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })? {
                println!("{:?}", row?);
            }
        }
        Command::ReviewSet { id, status } => {
            if c.execute(
                "UPDATE candidates SET status=?1 WHERE id=?2",
                rusqlite::params![status, id],
            )? != 1
            {
                bail!("unknown candidate")
            };
            println!("Review updated. Approval does not publish content.");
        }
        Command::ImportValidation { slug, file } => {
            let v: db::Validation = serde_json::from_str(&std::fs::read_to_string(file)?)?;
            db::record(&c, &slug, &v)?;
            println!("Evidence recorded; trust is the importing editor's responsibility.");
        }
        Command::CheckContent | Command::Export { .. } => unreachable!(),
    }
    Ok(())
}
async fn shutdown() {
    #[cfg(unix)]
    {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("install SIGTERM handler");
        tokio::select! {_ = tokio::signal::ctrl_c()=>{},_ = terminate.recv()=>{}}
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
