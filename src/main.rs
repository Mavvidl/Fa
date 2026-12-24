//! Démonstration de FaFs : adressage de Hilbert et stockage en mémoire.
//! Le programme s'arrête avec une erreur dès qu'une vérification échoue.

use std::error::Error;

use fafs::config::FaFsConfig;
use fafs::fractal::hilbert::HilbertCurve;
use fafs::fractal::Point2D;
use fafs::storage::block_device::BlockDevice;
use fafs::storage::memory::MemoryDevice;

/// Raccourci pour le type de retour des fonctions de ce fichier.
type AppResult = Result<(), Box<dyn Error>>;

fn main() -> AppResult {
    println!("================================");
    println!("       FaFs - Fa FileSystem");
    println!("================================");

    // Charger et valider la configuration avant tout le reste.
    let config = FaFsConfig::default();
    config.validate()?;

    println!("Block size: {} bytes", config.block_size);
    println!("Fractal depth: {}", config.fractal_depth);

    demo_hilbert(&config)?;
    demo_stockage(&config)?;

    println!("\nFaFs initialized successfully.");
    Ok(())
}

/// Encode un point, le décode et vérifie qu'on retrouve l'original.
fn demo_hilbert(config: &FaFsConfig) -> AppResult {
    let curve = HilbertCurve::new(config.fractal_depth)?;

    // Ce point exige une profondeur d'au moins 2 (grille 4 × 4).
    let point = Point2D { x: 2, y: 3 };
    let distance = curve.encode(point)?;
    let decoded = curve.decode(distance)?;

    println!("\nHilbert curve:");
    println!("Original point: ({}, {})", point.x, point.y);
    println!("Encoded address: {distance}");
    println!("Decoded point: ({}, {})", decoded.x, decoded.y);

    // Un aller-retour incorrect est une erreur, pas un simple affichage.
    if decoded != point {
        return Err("Hilbert : le point décodé diffère de l'original".into());
    }

    Ok(())
}

/// Écrit un bloc, le relit et compare les octets.
fn demo_stockage(config: &FaFsConfig) -> AppResult {
    let device = MemoryDevice::new(config.block_size, 1024)?;
    let taille = config.block_size as usize;

    // Motif variable : détecte mieux un décalage qu'une valeur unique.
    // 251 est premier, le motif ne s'aligne donc pas sur les puissances de 2.
    let data: Vec<u8> = (0..taille).map(|i| (i % 251) as u8).collect();
    let mut buffer = vec![0u8; taille];

    device.write_block(0, &data)?;
    device.read_block(0, &mut buffer)?;

    println!("\nMemory storage:");
    println!("Blocks: {}", device.block_count());

    if buffer != data {
        return Err("Stockage : les données relues diffèrent".into());
    }
    println!("Read successful: true");

    Ok(())
}
