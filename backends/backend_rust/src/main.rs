use std::path::{Path, PathBuf};

use actix_files::Files;
use actix_web::{App, HttpServer, Result, post, web::Form};
use serde::Deserialize;

#[derive(Deserialize)]
struct TestResponses {
    q1: u8,
}

#[post("/submit")]
async fn submit(form: Option<Form<TestResponses>>) -> Result<String> {
    match form {
        Some(form_data) => Ok(format!("Answer: {}", form_data.q1)),
        None => Ok("No form data, or structure doesn't match Rust struct".to_string()),
    }
}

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

    println!("Running at http://{address}:{port}");

    HttpServer::new(move || {
        // each thread has its own App
        App::new().service(submit).service(
            //serve files in "frontend/" directory at the root("/")
            Files::new("/", frontend_as_str.clone()).index_file("index.html"),
        )
    })
    .bind((address, port))?
    .run()
    .await
}
