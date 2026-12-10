use std::path::{Path, PathBuf};
use std::sync::Mutex;

use actix_files::Files;
use actix_web::web::{Json, JsonBody, Redirect};
use actix_web::{
    App, HttpServer, Result, post,
    web::{self, Form},
};
use actix_web::{HttpResponse, Responder, get};
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize)]
struct AppState {
    submissions: Mutex<Vec<TestSubmission>>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
struct TestSubmission {
    username: String,
    q1: u8,
}

#[get("/api/results")]
async fn results(app: web::Data<AppState>) -> impl Responder {
    let vec_submissions = app.submissions.lock().unwrap().clone();
    Json(vec_submissions)
}

#[post("/submit")]
async fn submit(form: Option<Form<TestSubmission>>, app: web::Data<AppState>) -> impl Responder {
    match form {
        Some(form_data) => {
            // update global struct with user submission
            let mut submissions = app.submissions.lock().unwrap();
            println!("Received form data: {:#?}", form_data);
            submissions.push(form_data.into_inner());

            // redirect to results.html
            Redirect::to("/results.html").see_other()
        }
        None => Redirect::to("/"), //todo: add explanation to user that form data was not valid, redirecting back to survey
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
