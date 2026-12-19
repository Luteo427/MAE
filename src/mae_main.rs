#[path = "mae_studio.rs"]
mod studio;
#[path = "mae_window.rs"]
mod window;
use mae::{Bank, Instance, Project, Result, render};
use std::path::Path;
fn main() {
    if let Err(error) = run() {
        eprintln!("MAE: {error}");
        std::process::exit(1)
    }
}
fn run() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let a = |i: usize| {
        args.get(i)
            .map(String::as_str)
            .ok_or("Missing argument. See mae help.")
    };
    match args.first().map(String::as_str) {
        None | Some("studio") => window::open(match args.get(1) {
            Some(p) => studio::Studio::open(Path::new(p))?,
            None => studio::Studio::default(),
        }),
        Some("showcase") => Project::showcase().save(Path::new(a(1)?)),
        Some("demo") => Project::demo().save(Path::new(a(1)?)),
        Some("build") => {
            let p = Project::load(Path::new(a(1)?))?;
            let b = match args.get(3) {
                Some(name) => Bank::compile_group(&p, name)?,
                None => Bank::compile(&p)?,
            };
            b.save(Path::new(a(2)?))
        }
        Some("list") => {
            for e in Bank::load(Path::new(a(1)?))?
                .project
                .events
                .into_iter()
                .filter(|e| e.owner.is_none())
            {
                println!("event:/{}", e.name)
            }
            Ok(())
        }
        Some("render") => {
            let b = Bank::load(Path::new(a(1)?))?;
            render(
                &b,
                b.event(a(2)?)?,
                Path::new(a(3)?),
                args.get(4).map(|s| s.parse()).transpose()?,
            )
        }
        Some("live") => {
            let b = Bank::load(Path::new(a(1)?))?;
            let mut audio = mae::AudioSystem::open(b)?;
            let live = mae::live::LiveServer::open(
                args.get(2)
                    .map(|p| p.parse())
                    .transpose()?
                    .unwrap_or(mae::live::LIVE_PORT),
            )?;
            println!("MAE live on localhost:{}", live.port()?);
            loop {
                live.update(&mut audio)?;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        Some("play") => {
            let b = Bank::load(Path::new(a(1)?))?;
            let (source, _) = Instance::start(&b, b.event(a(2)?)?, 1)?;
            let (_stream, handle) = rodio::OutputStream::try_default()?;
            let sink = rodio::Sink::try_new(&handle)?;
            sink.append(source);
            sink.sleep_until_end();
            Ok(())
        }
        Some("help" | "--help" | "-h") => {
            println!(
                "MAE Studio\n  studio [project.mae]\n  demo project.mae\n  showcase project.mae\n  build project.mae bank.maebank [group]\n  list bank.maebank\n  live bank.maebank [port]\n  play bank.maebank EVENT\n  render bank.maebank EVENT output.wav [seconds]"
            );
            Ok(())
        }
        _ => Err("Unknown command. See mae help.".into()),
    }
}
