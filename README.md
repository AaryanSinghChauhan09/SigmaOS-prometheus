# SigmaOS-prometheus

> Prometheus monitoring service manager

Manages the Prometheus monitoring service for SigmaOS — install, configure,
and supervise `prometheus` + exporters as a system service.

## Details

- **Kind:** shell script (`sigmaos_prometheus`)
- **Language:** POSIX sh (bash-compatible)
- **Maturity:** Stable — `bash -n` clean; `--help` verified
- **License:** GPL-3.0-or-later

## Build & Test

```sh
bash -n sigmaos-prometheus
./sigmaos-prometheus --help
```

## Usage

```sh
./sigmaos-prometheus <add|list|remove> [name] [path]
./sigmaos-prometheus --help
```

## What's next

Desktop integration — see `COMPONENT.toml`.

## See Also

- [SigmaOS-metrics-collection](https://github.com/AaryanSinghChauhan09/SigmaOS-metrics-collection)
- [SigmaOS-grafana](https://github.com/AaryanSinghChauhan09/SigmaOS-grafana)
