// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-FileCopyrightText: 2025 Sandro Santilli
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};

use actix_files::Files;
use actix_web::{App, HttpServer};
use indoc::formatdoc;

const DEFAULT_PREVIEW_IP: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));
const DEFAULT_PREVIEW_PORT: u16 = 8080;

/// When DEFAULT_PREVIEW_PORT is unavailable, we try DEFAULT_PREVIEW_PORT + 1,
/// then DEFAULT_PREVIEW_PORT + 2, etc., but after MAX_PORT_ATTEMPTS
/// iterations we stop, as probably something is else is wrong then, rather
/// than all ports taken.
const MAX_PORT_ATTEMPTS: u16 = 10;

#[actix_web::main]
pub async fn serve_preview(
    build_dir: &Path,
    ip_requested: Option<IpAddr>,
    port_requested: Option<u16>
) -> Result<(), String> {
    let bind_server = |build_dir_moving: PathBuf, ip: IpAddr, port: u16| {
        HttpServer::new(move || {
            App::new()
                .service(
                    Files::new("/", &build_dir_moving)
                        .redirect_to_slash_directory()
                        .index_file("index.html")
                )
        })
            .bind((ip, port))
    };

    let ip = ip_requested.unwrap_or(DEFAULT_PREVIEW_IP);

    let (server, port_bound) = if let Some(port) = port_requested {
        match bind_server(build_dir.to_owned(), ip, port) {
            Ok(server) => (server, port),
            Err(err) => {
                let err = format!("Could not bind preview server to {ip}:{port} ({err})");
                return Err(err);
            }
        }
    } else {
        let mut port = DEFAULT_PREVIEW_PORT;

        loop {
            match bind_server(build_dir.to_owned(), ip, port) {
                Ok(server) => break (server, port),
                Err(err) => {
                    if port > DEFAULT_PREVIEW_PORT + MAX_PORT_ATTEMPTS {
                        let err = formatdoc!("
                            Could not bind preview server to {ip} on any port in the range {DEFAULT_PREVIEW_PORT}-{port} (last error was {err}).
                            Use --preview-port to manually set a port, --preview-ip to manually set an ip and/or check that no other issue is at play.
                        ");

                        return Err(err);
                    }

                    port += 1;
                }
            }
        }
    };

    let url = format!("http://{ip}:{port_bound}");

    // TODO: CLI/GUI specific dual handling
    println!("Serving the site preview at {url} (open this address in your browser)");
    println!("Press Ctrl+C to shut down the preview server (e.g. to perform another build)");

    let open_browser = || async {
        if webbrowser::open(&url).is_err() {
            // TODO: How to get this to bubble up, out of the async closure?
            // (maybe hyper8 codebase has a solution?)
            eprintln!("Could not open browser for previewing the site")
        }
    };

    tokio::join!(server.run(), open_browser()).0.unwrap();

    Ok(())
}
