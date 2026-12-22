// Prevents an extra console window on Windows when this crate is checked there.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    itsuki_mobile_lib::run()
}
