fn main() {
    let data_dir = fiber::real_backend::default_data_dir();
    if let (Some(url), _) = fiber::resolver_ollama_url(Some(&data_dir)) {
        println!("{url}");
    }
}
