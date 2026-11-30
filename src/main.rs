use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/prometheus.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/prometheus.json"))
}
fn load() -> sigmaos_prometheus::PrometheusConfig {
    let path = state_path();
    if path.exists() {
        sigmaos_prometheus::PrometheusConfig::from_json(&fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|_| sigmaos_prometheus::PrometheusConfig::new())
    } else {
        sigmaos_prometheus::PrometheusConfig::new()
    }
}
fn save(cfg: &sigmaos_prometheus::PrometheusConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-prometheus <command>\ncommands: add list remove path");
        return Ok(());
    }
    match args[0].as_str() {
        "add" => {
            if args.len() < 3 {
                return Err("usage: sigmaos-prometheus add <name> <value>".into());
            }
            let mut cfg = load();
            cfg.add_metric(sigmaos_prometheus::Metric {
                name: args[1].clone(),
                value: args[2].parse()?,
                labels: BTreeMap::new(),
            })?;
            save(&cfg)?;
            println!("metric '{}' added", args[1]);
        }
        "list" => {
            for metric in load().list_metrics() {
                println!("{}: {}", metric.name, metric.value);
            }
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-prometheus remove <name>".into());
            }
            let mut cfg = load();
            cfg.metrics.remove(&args[1]);
            save(&cfg)?;
            println!("metric '{}' removed", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
