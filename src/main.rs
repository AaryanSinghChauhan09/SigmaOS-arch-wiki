// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-wiki-client <command>");
        eprintln!("commands: add get list-category save load");
        return Ok(());
    }

    let mut manager = sigmaos_wiki_client::WikiManager::new();

    match args[0].as_str() {
        "add" => {
            if args.len() < 4 {
                return Err("usage: sigmaos-wiki-client add <title> <category> <content>".into());
            }
            let page = sigmaos_wiki_client::WikiPage {
                title: args[1].clone(),
                content: args[3].clone(),
                category: args[2].clone(),
                updated_at: chrono::Utc::now().to_rfc3339(),
            };
            manager.add_page(page);
            println!("page '{}' added", args[1]);
        }
        "get" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-wiki-client get <title>".into());
            }
            if let Some(page) = manager.get_page(&args[1]) {
                println!("title: {}", page.title);
                println!("category: {}", page.category);
                println!("content:\n{}", page.content);
            } else {
                eprintln!("page not found: {}", args[1]);
            }
        }
        "list-category" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-wiki-client list-category <category>".into());
            }
            for page in manager.list_by_category(&args[1]) {
                println!("{}", page.title);
            }
        }
        "save" => {
            let path = sigmaos_wiki_client::WikiManager::state_path();
            manager.save_to(&path)?;
            println!("wiki saved to {}", path.display());
        }
        "load" => {
            let path = sigmaos_wiki_client::WikiManager::state_path();
            manager = sigmaos_wiki_client::WikiManager::load_from(&path)?;
            println!(
                "wiki loaded from {} ({} pages)",
                path.display(),
                manager.pages.len()
            );
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
