//! SigmaOS-evolution CLI — front-end over the `SigmaOS_evolution` integration library.
//!
//! Commands: status, version, accounts, launch <uris...>, compose <mailto:...>.
//! `launch`/`compose` start the real Evolution binary and need a session.

use SigmaOS_evolution::{Evolution, EvolutionConfig};
use std::process::exit;

fn usage() -> ! {
    eprintln!("Usage: sigmaos-evolution <command> [args]");
    eprintln!("Commands:");
    eprintln!("  status              Detection + config paths");
    eprintln!("  version             Application version");
    eprintln!("  accounts            List configured mail accounts");
    eprintln!("  launch <uris...>    Open mailto:/folder: URIs");
    eprintln!("  compose <mailto:..> Compose a new message");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let cfg = EvolutionConfig::new();
    let app = Evolution::detect().ok();

    match args[0].as_str() {
        "status" => {
            match &app {
                Some(a) => println!("installed: yes ({:?})", a.backend()),
                None => println!("installed: no"),
            }
            println!("config: {}", cfg.config_path.display());
            println!("mail:   {}", cfg.mail_path.display());
        }
        "version" => match &app {
            Some(a) => println!("{}", a.version().unwrap_or_else(|e| format!("error: {e}"))),
            None => {
                eprintln!("sigmaos-evolution: not installed");
                exit(1);
            }
        },
        "accounts" => match cfg.list_accounts() {
            Ok(list) => {
                if list.is_empty() {
                    println!("(no accounts in {})", cfg.mail_path.display());
                }
                for a in list {
                    println!("{a}");
                }
            }
            Err(e) => {
                eprintln!("sigmaos-evolution: {e}");
                exit(1);
            }
        },
        "launch" => {
            let uris: Vec<std::path::PathBuf> =
                args.iter().skip(1).map(std::path::PathBuf::from).collect();
            if uris.is_empty() {
                usage();
            }
            let app = app.unwrap_or_else(|| {
                eprintln!("sigmaos-evolution: not installed");
                exit(1);
            });
            match app.launch(&uris) {
                Ok(child) => println!("launched (pid {})", child.id()),
                Err(e) => {
                    eprintln!("sigmaos-evolution: {e}");
                    exit(1);
                }
            }
        }
        "compose" => {
            let uri = args.get(1).unwrap_or_else(|| usage());
            if !uri.starts_with("mailto:") {
                eprintln!("sigmaos-evolution: expected a mailto: URI");
                exit(2);
            }
            let app = app.unwrap_or_else(|| {
                eprintln!("sigmaos-evolution: not installed");
                exit(1);
            });
            match app.compose(uri) {
                Ok(child) => println!("compose launched (pid {})", child.id()),
                Err(e) => {
                    eprintln!("sigmaos-evolution: {e}");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }
}
