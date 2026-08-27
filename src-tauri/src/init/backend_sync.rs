use crate::backend_sync::ApiClient;

pub async fn run_backend_sync() {
    // TODO:
    //      - Fill persistent storage with lifting types
    //      - Load ApiClient into app state
    let client = ApiClient::new("http://localhost:6000");

    let response = client.get_all_lifting_types()
        .await
        .expect("API pull failure");

    println!("Response: {:?}", response);
}