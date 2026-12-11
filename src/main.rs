#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(e) = procrustes::gui::run() {
        procrustes::gui::show_error(&procrustes::gui::window_error_message(&e));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
