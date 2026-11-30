use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/notification-center.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/notification-center.json")) }
fn load() -> sigmaos_notification_center::NotificationCenterConfig {
    let path = state_path();
    if path.exists() { sigmaos_notification_center::NotificationCenterConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_notification_center::NotificationCenterConfig::new()) }
    else { sigmaos_notification_center::NotificationCenterConfig::new() }
}
fn save(cfg: &sigmaos_notification_center::NotificationCenterConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-notification-center <command>\ncommands: add list remove clear path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 { return Err("usage: sigmaos-notification-center add <id> <app> <title> <body>".into()); }
            let mut cfg = load();
            cfg.add_notification(sigmaos_notification_center::Notification { id: args[1].clone(), app: args[2].clone(), title: args[3].clone(), body: args[4..].join(" ") })?;
            save(&cfg)?;
            println!("notification '{}' added", args[1]);
        }
        "list" => { for notif in load().list_notifications() { println!("{}: [{}] {} - {}", notif.id, notif.app, notif.title, notif.body); } }
        "remove" => {
            if args.len() != 2 { return Err("usage: sigmaos-notification-center remove <id>".into()); }
            let mut cfg = load();
            cfg.notifications.remove(&args[1]);
            save(&cfg)?;
            println!("notification '{}' removed", args[1]);
        }
        "clear" => { let cfg = sigmaos_notification_center::NotificationCenterConfig::new(); save(&cfg)?; println!("notifications cleared"); }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
