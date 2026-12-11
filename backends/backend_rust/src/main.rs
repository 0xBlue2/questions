use std::path::{Path, PathBuf};

use actix_files::Files;
use actix_web::web;
use actix_web::{App, HttpServer};

mod models;
mod routes;

use models::AppState;
use routes::{results, submit};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let address = "0.0.0.0";
    let port = 80;
    let mut frontend_dir: PathBuf = Path::new(file!()).canonicalize()?;
    frontend_dir.pop();
    frontend_dir.pop();
    frontend_dir.pop();
    frontend_dir.pop();
    frontend_dir.push("frontend");

    let frontend_as_str = frontend_dir.into_string().map_err(|_err| {
        std::io::Error::other(
            "couldn't convert frontend directory to String - must contain invalid/bad unicode",
        )
    })?;

    println!();
    println!("Running at http://{address}:{port}");

    // web::Data creates an Arc
    // this creates an Arc around a struct, and tells Rust to "clone" (pass out) pointers instead of trying to clone the entire struct
    // since we now have multiple pointers to the same object, we need to ensure it is only changed atomically
    // which the mutexes do with lock()
    let app_state = web::Data::new(AppState::default());

    HttpServer::new(move || {
        // each thread has its own App
        App::new()
            .app_data(app_state.clone())
            .service(submit)
            .service(results)
            .service(
                //serve files in "frontend/" directory at the root("/")
                Files::new("/", frontend_as_str.clone()).index_file("index.html"),
            )
    })
    .bind((address, port))?
    .run()
    .await
}
