#[macro_use] extern crate rocket;

use rocket::serde::{Deserialize, json::Json};
use rocket::State;
use mysql_async::{Pool, Opts, prelude::Queryable};
use std::env;
use dotenv::dotenv;
use lettre::{Message, SmtpTransport, Transport};
use lettre::transport::smtp::authentication::Credentials;
use rocket::fs::{FileServer, NamedFile};
use std::path::Path;

// Estructura para la base de datos
struct DbPool(Pool);

// Estructura para la solicitud de contacto
#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct ContactRequest<'r> {
    name: &'r str,
    email: &'r str,
    message: &'r str,
}

/*
  NOTA: Asegúrate de tener una base de datos MySQL en ejecución y de haber creado
  la base de datos y la tabla necesarias con las siguientes sentencias SQL:

  CREATE DATABASE IF NOT EXISTS webapp;
  USE webapp;
  CREATE TABLE IF NOT EXISTS contacts (
      id INT AUTO_INCREMENT PRIMARY KEY,
      name VARCHAR(255) NOT NULL,
      email VARCHAR(255) NOT NULL,
      message TEXT NOT NULL,
      created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
  );
*/

#[catch(404)]
async fn not_found() -> Option<NamedFile> {
    NamedFile::open(Path::new("frontend/dist/index.html")).await.ok()
}

#[post("/api/contact", data = "<contact_request>")]
async fn contact(contact_request: Json<ContactRequest<'_>>, pool: &State<DbPool>) -> &'static str {
    // Guardar en la base de datos
    let mut conn = pool.0.get_conn().await.unwrap();
    let query = r"INSERT INTO contacts (name, email, message) VALUES (?, ?, ?)";
    conn.exec_drop(
        query,
        (contact_request.name, contact_request.email, contact_request.message),
    ).await.unwrap();
    println!("Saved contact request from: {}", contact_request.name);

    // Enviar correo de notificación
    send_contact_email(&contact_request).await;

    "Message received, saved, and notification sent!"
}

async fn send_contact_email(contact_info: &ContactRequest<'_>) {
    let smtp_server = env::var("SMTP_SERVER").expect("SMTP_SERVER must be set");
    let smtp_username = env::var("SMTP_USERNAME").expect("SMTP_USERNAME must be set");
    let smtp_password = env::var("SMTP_PASSWORD").expect("SMTP_PASSWORD must be set");
    let smtp_from = env::var("SMTP_FROM").expect("SMTP_FROM must be set");
    let smtp_to = env::var("SMTP_TO").expect("SMTP_TO must be set");

    let email = Message::builder()
        .from(smtp_from.parse().unwrap())
        .to(smtp_to.parse().unwrap())
        .subject("New Contact Request")
        .body(format!(
            "You have a new contact request:\n\nName: {}\nEmail: {}\nMessage: {}",
            contact_info.name, contact_info.email, contact_info.message
        ))
        .unwrap();

    let creds = Credentials::new(smtp_username, smtp_password);

    let mailer = SmtpTransport::relay(&smtp_server)
        .unwrap()
        .credentials(creds)
        .build();

    match mailer.send(&email) {
        Ok(_) => println!("Email sent successfully!"),
        Err(e) => eprintln!("Could not send email: {:?}", e),
    }
}

#[launch]
fn rocket() -> _ {
    dotenv().ok(); // Carga las variables de entorno del archivo .env

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let opts = Opts::from_url(&database_url).unwrap();
    let pool = Pool::new(opts);

    rocket::build()
        .manage(DbPool(pool))
        .mount("/", routes![contact])
        .mount("/", FileServer::from("frontend/dist"))
        .register("/", catchers![not_found])
}