use actix_web::web::{Json, Data};
use actix_web::Responder;
use actix_web::get;
use crate::models::AppState;

#[get("/api/results")]
pub async fn results(app: Data<AppState>) -> impl Responder {
    let vec_submissions = app.submissions.lock().unwrap().clone();
    Json(vec_submissions)
}
