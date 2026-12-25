use std::env;

fn main() {
    let path = std::path::PathBuf::from(env::args().nth(1).expect("native package path"));
    let package = horizon_mod_package::Package::read(&path).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    assert!(package.is_native(), "package is not native");
    assert_eq!(package.manifest.id, "vehicleuke");
    let native = package.manifest.native.as_ref().expect("native manifest");
    assert_eq!(native.mixin.len(), 22, "mixin count");
    assert_eq!(native.module.len(), 1, "support module count");
    let module = &native.module[0];
    assert_eq!(module.id, "car-roles");
    assert_eq!(
        module.file,
        "crates/horizon-client/src/game/entities/seats.rs"
    );
    assert_eq!(module.name, "vehicleuke_roles");
    assert_eq!(module.source, "src/mixins/roles.rs");
    assert_eq!(module.visibility.as_deref(), Some("pub(crate)"));
    for name in native
        .mixin
        .iter()
        .map(|row| row.helper.as_str())
        .chain(std::iter::once(module.source.as_str()))
    {
        let present = if path.is_dir() {
            path.join(name).is_file()
        } else {
            horizon_mod_package::Package::entry(&path, name, 1 << 20)
                .unwrap()
                .is_some()
        };
        assert!(present, "missing package file {name}");
    }
    println!(
        "Horizon accepted {} {} ({} mixins, {} support module)",
        package.manifest.id,
        package.manifest.version,
        native.mixin.len(),
        native.module.len()
    );
}
