use crate::alfred_result_items::AlfredResultItems;
use crate::result::Bookmark;
use clap::Parser;

mod alfred_result_items;
mod api;
mod result;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Sinan API Key (Required)
    #[arg(long, short, value_name = "key", required = true)]
    key: String,

    /// Sinan API Server
    /// Default: api.sinan.host
    #[arg(
        long,
        short,
        value_name = "server",
        default_value = "https://api.sinan.host"
    )]
    server: String,

    /// Search keyword
    #[arg(long, value_name = "search", default_value = "hafo")]
    search: String,
}
#[tokio::main]
async fn main() {
    let args = Args::parse();
    let resp = api::get_sinan_bookmarks(&args.key, &args.server, &args.search);
    let bookmarks: Vec<Bookmark> = match resp.await {
        Some(result) => result.data,
        None => {
            vec![]
        }
    };
    let items: AlfredResultItems = alfred_result_items::generate_alfred_items(&bookmarks);
    println!("{}", items.to_json())
}
