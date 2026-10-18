// SPDX-FileCopyrightText: 2023-2026 Simon Repp
// SPDX-FileCopyrightText: 2025 Sandro Santilli
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

use actix_files::Files;
use actix_web::rt;
use actix_web::{App, HttpServer};
use indoc::formatdoc;

use crate::DEFAULT_IP;
use crate::{default_ports_display, default_ports_iter};

/// Returns either the url of the started server or a message why starting the
/// server failed. Note that the build_dir must exist before this is called,
/// otherwise actix_files cannot be bound to serve from the (not yet
/// existing) directory.
#[actix_web::main]
pub async fn serve_preview(
    build_dir: &Path,
    ip_requested: Option<IpAddr>,
    port_requested: Option<u16>
) -> Result<String, String> {
    let ip = ip_requested.unwrap_or(DEFAULT_IP);

    // Server initialization happens async in a new thread, so we use a
    // channel to communicate success/failure between the thread and this
    // function
    let (sender, receiver) = mpsc::channel();

    let build_dir = build_dir.to_path_buf();

    thread::spawn(move || {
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

        let (server, port_bound) = if let Some(port) = port_requested {
            match bind_server(build_dir, ip, port) {
                Ok(server) => (server, port),
                Err(err) => {
                    let message = format!("Could not bind preview server to {ip}:{port} ({err})");
                    sender.send(Err(message)).unwrap();
                    return;
                }
            }
        } else {
            let mut default_ports = default_ports_iter().peekable();

            loop {
                let port = default_ports.next().unwrap();

                match bind_server(build_dir.to_path_buf(), ip, port) {
                    Ok(server) => break (server, port),
                    Err(err) => {
                        if default_ports.peek().is_none() {
                            let default_ports_display = default_ports_display();

                            let message = formatdoc!("
                                Could not bind preview server to {ip} on any of the default ports ({default_ports_display}).
                                The last error was: {err}
                                Inspect your system and ensure that at least one of the default ports is free to use by Faircamp.
                                When running from the command line you can use --preview-port to manually set a port to work around this as well.
                            ");

                            sender.send(Err(message)).unwrap();

                            return;
                        }
                    }
                }
            }
        };

        let url = format!("http://{ip}:{port_bound}");

        let send_url = || async { sender.send(Ok(url)).unwrap(); };
        rt::System::new().block_on(async move {
            // Using `biased` here is an attempt to make (more) sure that running the server
            // takes the first turn and send_url is only invoked once the server first hands
            // over the thread (because it's done initializing).
            // (see https://docs.rs/tokio/latest/tokio/macro.join.html#fairness)
            tokio::join!(
                biased;
                server.run(),
                send_url()
            ).0.unwrap()
        });
    });

    // The thread in which the server runs returns a single value over the
    // channel, either the url of the server or the error why it could not be
    // started.
    receiver.recv().unwrap()
}
