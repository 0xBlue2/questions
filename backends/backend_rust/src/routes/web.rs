use actix_web::web::{Form, Data};
use actix_web::{Responder, post};
use actix_web::web::Redirect;
use crate::models::{AppState, TestSubmission};

#[post("/submit")]
pub async fn submit(form: Option<Form<TestSubmission>>, app: Data<AppState>) -> impl Responder {
    match form {
        Some(form_data) => {
            let mut submissions = app.submissions.lock().unwrap();
            println!("Received form data: {:#?}", form_data);
            submissions.push(form_data.into_inner());
            Redirect::to("/results.html").see_other()
        }
        None => Redirect::to("/"),
    }
}
