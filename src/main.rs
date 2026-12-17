// SPDX-License-Identifier: AGPL-3.0-or-later

#[cfg(any(target_os = "linux", test))]
mod flick;
#[cfg(any(target_os = "linux", test))]
mod tube;

fn main() {
    #[cfg(target_os = "linux")]
    {
        let options = pshell_kit::window::Options {
            id: "flick",
            title: "Flick",
            defaults: Default::default(),
        };
        if let Err(error) = pshell_kit::window::run(Box::<flick::Flick>::default(), options) {
            eprintln!("Flick: {error}");
            std::process::exit(1);
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("Flick requires a Linux Wayland session.");
        std::process::exit(1);
    }
}
