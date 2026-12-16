// Ligeirinho Launcher — GPL-3.0-only
// Sem console extra no Windows em release.
#![windows_subsystem = "windows"]

fn main() {
    ligeirinho_launcher_lib::run()
}
