mod utils;
mod invoke;

use tauri::Manager;
use utils::audio::AudioPlayer;
use utils::init::init;
use invoke::exit::exit;
use invoke::file::{
    read, read_rjs,read_json,
    write,write_json
};
use invoke::audio::{
    loadBgm, loadDialogue, loadSfx,
    playBgm, stopBgm, setBgmVolume,
    playDialogue, stopDialogue, setDialogueVolume,
    playSfx, stopAllSfx, setSfxVolume,
    fadePlayBgm, fadeOutStopBgm,
    fadePlayDialogue, fadeOutStopDialogue,
    fadePlaySfx,
    pauseAll, resumeAll,
    pauseBgm, resumeBgm,
    pauseDialogue, resumeDialogue,
    pauseAllSfx, resumeAllSfx,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_prevent_default::init())
        .invoke_handler(tauri::generate_handler![
            exit,
            read, read_rjs, read_json,
            write,write_json,
            loadBgm, loadDialogue, loadSfx,
            playBgm, stopBgm, setBgmVolume,
            playDialogue, stopDialogue, setDialogueVolume,
            playSfx, stopAllSfx, setSfxVolume,
            fadePlayBgm, fadeOutStopBgm,
            fadePlayDialogue, fadeOutStopDialogue,
            fadePlaySfx,
            pauseAll, resumeAll,
            pauseBgm, resumeBgm,
            pauseDialogue, resumeDialogue,
            pauseAllSfx, resumeAllSfx
        ])
        .on_window_event(|_window, _event| {
            #[cfg(mobile)]
            match _event {
                tauri::WindowEvent::Suspended => {
                    if let Err(error) = _window.state::<AudioPlayer>().set_lifecycle_paused(true) {
                        eprintln!("Failed to pause audio on app suspend: {error}");
                    }
                }
                tauri::WindowEvent::Resumed => {
                    if let Err(error) = _window.state::<AudioPlayer>().set_lifecycle_paused(false) {
                        eprintln!("Failed to resume audio on app resume: {error}");
                    }
                }
                _ => {}
            }
        })
        .setup(|app| {
            let audio_players = AudioPlayer::new(app.handle().clone())
                .map_err(std::io::Error::other)?;
            app.manage(audio_players);
            if let Err(error) = init(app.handle().clone()) {
                eprintln!("Failed to initialize the window: {error}");
                return Err(std::io::Error::other(error).into());
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
