use dotenvy;
use std::env;

fn main() {
    dotenvy::dotenv().ok();

    let url = env::var("NEXTCLOUD_URL");
    println!("NEXTCLOUD_URL = {:?}", url);
}
