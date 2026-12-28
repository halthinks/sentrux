#[cfg(feature = "gui")]
fn main() -> eframe::Result<()> {
    sentrux_bin::run()
}

#[cfg(not(feature = "gui"))]
fn main() {
    if let Err(e) = sentrux_bin::run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
