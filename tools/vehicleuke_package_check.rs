use std::{env, path::Path};

fn main() {
    let path = env::args().nth(1).expect("native package path");
    let package = horizon_mod_package::Package::read(Path::new(&path)).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    assert!(package.is_native(), "package is not native");
    assert_eq!(package.manifest.id, "vehicleuke");
    println!(
        "Horizon accepted {} {}",
        package.manifest.id, package.manifest.version
    );
}
