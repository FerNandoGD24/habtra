use backend::Backend;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = Backend::new("sqlite://habtra.db").await?;

    let grids = backend.get_grids().await;

    println!("Mes actual: {}/{}", grids.current.month, grids.current.year);
    println!("Total hábitos mes actual: {}", grids.current.habits.len());

    Ok(())
}
