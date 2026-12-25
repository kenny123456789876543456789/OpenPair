use bluer::{Session, Result};

#[tokio::main]
async fn main() -> Result<()> {
    println!("================================");
    println!("       OpenPair v0.1.0");
    println!(" Universal Bluetooth Pairing");
    println!("================================\n");

    println!("[INIT] Initializing Bluetooth...");

    let session = Session::new().await?;

    println!("[OK] BlueZ session initialized.");

    let adapter_names = session.adapter_names().await?;

    if adapter_names.is_empty() {
        println!("[WARN] No Bluetooth adapters found.");
    }

    for name in adapter_names {
        let adapter = session.adapter(&name)?;

        println!("\n[ADAPTER] {}", name);
        println!("[INFO] Address: {}", adapter.address().await?);
        println!("[INFO] Powered: {}", adapter.is_powered().await?);
    }

    println!("\nOpenPair initialization complete.");

    Ok(())
}
