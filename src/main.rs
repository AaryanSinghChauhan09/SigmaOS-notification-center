// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;
use std::path::PathBuf;

fn state_path() -> PathBuf {
    sigmaos_notification_center::NotificationCenterConfig::state_path()
}

fn load() -> sigmaos_notification_center::NotificationCenterConfig {
    let path = state_path();
    sigmaos_notification_center::NotificationCenterConfig::load_from(&path)
        .unwrap_or_else(|_| sigmaos_notification_center::NotificationCenterConfig::new())
}

fn save(
    cfg: &sigmaos_notification_center::NotificationCenterConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    cfg.save_to(&path).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-notification-center <command>");
        eprintln!("commands: add list remove dismiss acknowledge clear dnd path");
        return Ok(());
    }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 {
                return Err(
                    "usage: sigmaos-notification-center add <id> <app> <title> <body> [priority]"
                        .into(),
                );
            }
            let mut cfg = load();
            let mut notif = sigmaos_notification_center::Notification::new(
                &args[1],
                &args[2],
                &args[3],
                args[4..].join(" "),
            )?;
            if args.len() > 5 {
                let priority = match args[5].as_str() {
                    "low" => sigmaos_notification_center::Priority::Low,
                    "normal" => sigmaos_notification_center::Priority::Normal,
                    "high" => sigmaos_notification_center::Priority::High,
                    "urgent" => sigmaos_notification_center::Priority::Urgent,
                    _ => return Err("priority must be: low, normal, high, urgent".into()),
                };
                notif = notif.with_priority(priority);
            }
            cfg.add_notification(notif)?;
            save(&cfg)?;
            println!("notification '{}' added", args[1]);
        }
        "list" => {
            let cfg = load();
            for notif in cfg.list_notifications() {
                println!(
                    "{}: [{}] {} (priority: {:?}) - {}",
                    notif.id, notif.app, notif.title, notif.priority, notif.body
                );
            }
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-notification-center remove <id>".into());
            }
            let mut cfg = load();
            cfg.remove_notification(&args[1])?;
            save(&cfg)?;
            println!("notification '{}' removed", args[1]);
        }
        "dismiss" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-notification-center dismiss <id>".into());
            }
            let mut cfg = load();
            cfg.dismiss_notification(&args[1])?;
            save(&cfg)?;
            println!("notification '{}' dismissed", args[1]);
        }
        "acknowledge" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-notification-center acknowledge <id>".into());
            }
            let mut cfg = load();
            cfg.acknowledge_notification(&args[1])?;
            save(&cfg)?;
            println!("notification '{}' acknowledged", args[1]);
        }
        "clear" => {
            let mut cfg = load();
            cfg.clear_all();
            save(&cfg)?;
            println!("notifications cleared");
        }
        "dnd" => {
            let mut cfg = load();
            let dnd = cfg.toggle_dnd();
            save(&cfg)?;
            println!("do not disturb: {}", if dnd { "on" } else { "off" });
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
