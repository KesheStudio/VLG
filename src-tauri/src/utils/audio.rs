use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use kira::{
    AudioManager, AudioManagerSettings, DefaultBackend, Tween,
    sound::{PlaybackState, static_sound::{StaticSoundData, StaticSoundHandle}},
};

type Reply = Sender<Result<(), String>>;

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
enum AudioEventType { Start, End, Stop, Pause, Resume, FadeStart, FadeEnd, Error }

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
enum AudioEventTrack { Bgm, Dialogue, Sfx }

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
enum AudioEventReason { Natural, Manual, Replaced, Fade }

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AudioEvent {
    #[serde(rename = "type")]
    event_type: AudioEventType,
    track: AudioEventTrack,
    key: String,
    playback_id: u64,
    timestamp: u64,
    reason: Option<AudioEventReason>,
    message: Option<String>,
}

fn timestamp_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

const FADE_FRAME_MS: u64 = 16;
const FADE_TWEEN_MS: u64 = 32;
const FADE_POLL_MS: u64 = 8;
const IDLE_POLL: Duration = Duration::from_secs(30);
const AUDIO_EVENT_NAME: &str = "vlg://audio";

#[derive(Clone, Copy)]
enum Track {
    Bgm,
    Dialogue,
    Sfx(u64),
}

enum Command {
    Load(Track, String, Vec<u8>, Reply),
    Play(Track, String, Vec<u8>, bool, u64, Reply),
    Stop(Track, Reply),
    SetVolume(Track, f32, Reply),
    FadePlay(Track, String, Vec<u8>, bool, u64, u64, f32, f32, Reply),
    FadeOut(Track, u64, f32, Reply),
    PauseAll(Reply),
    ResumeAll(Reply),
    Pause(Track, Reply),
    Resume(Track, Reply),
    #[cfg_attr(not(mobile), allow(dead_code))]
    Lifecycle(bool, Reply),
}

pub struct AudioPlayer {
    tx: Sender<Command>,
    next_sfx_id: AtomicU64,
    next_playback_id: AtomicU64,
    loaded_keys: Mutex<HashSet<(u8, String)>>,
}

impl AudioPlayer {
    pub fn new(app_handle: AppHandle) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("vlg-audio-engine".into())
            .spawn(move || {
                let backend = match KiraBackend::new(app_handle.clone()) {
                    Ok(backend) => backend,
                    Err(error) => {
                        let _ = ready_tx.send(Err(error));
                        return;
                    }
                };
                if ready_tx.send(Ok(())).is_ok() {
                    run_worker(rx, backend);
                }
            })
            .map_err(|e| format!("cannot start audio worker: {e}"))?;
        ready_rx
            .recv()
            .map_err(|_| "audio worker exited during initialization".to_string())??;
        Ok(Self {
            tx,
            next_sfx_id: AtomicU64::new(1),
            next_playback_id: AtomicU64::new(1),
            loaded_keys: Mutex::new(HashSet::new()),
        })
    }

    fn send(&self, build: impl FnOnce(Reply) -> Command) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx.send(build(reply_tx)).map_err(|_| "audio worker is unavailable".to_string())?;
        reply_rx.recv().map_err(|_| "audio worker did not return a result".to_string())?
    }

    pub fn load_bgm(&self, key: String, bytes: Vec<u8>) -> Result<(), String> {
        self.send(|r| Command::Load(Track::Bgm, key.clone(), bytes, r))?;
        self.mark_loaded(0, key)
    }
    pub fn load_dialogue(&self, key: String, bytes: Vec<u8>) -> Result<(), String> {
        self.send(|r| Command::Load(Track::Dialogue, key.clone(), bytes, r))?;
        self.mark_loaded(1, key)
    }
    pub fn load_sfx(&self, key: String, bytes: Vec<u8>) -> Result<(), String> {
        self.send(|r| Command::Load(Track::Sfx(0), key.clone(), bytes, r))?;
        self.mark_loaded(2, key)
    }
    fn mark_loaded(&self, category: u8, key: String) -> Result<(), String> {
        self.loaded_keys.lock().map_err(|_| "audio cache lock poisoned".to_string())?.insert((category, key));
        Ok(())
    }
    pub fn is_bgm_loaded(&self, key: &str) -> bool { self.loaded_keys.lock().map(|s| s.contains(&(0, key.to_owned()))).unwrap_or(false) }
    pub fn is_dialogue_loaded(&self, key: &str) -> bool { self.loaded_keys.lock().map(|s| s.contains(&(1, key.to_owned()))).unwrap_or(false) }
    pub fn is_sfx_loaded(&self, key: &str) -> bool { self.loaded_keys.lock().map(|s| s.contains(&(2, key.to_owned()))).unwrap_or(false) }
    pub fn play_bgm(&self, key: String, bytes: Vec<u8>, looping: bool) -> Result<(), String> {
        let playback_id = self.next_playback_id.fetch_add(1, Ordering::Relaxed);
        self.send(|r| Command::Play(Track::Bgm, key.clone(), bytes, looping, playback_id, r))?;
        self.mark_loaded(0, key)
    }
    pub fn stop_bgm(&self) -> Result<(), String> { self.send(|r| Command::Stop(Track::Bgm, r)) }
    pub fn set_bgm_volume(&self, v: f32) -> Result<(), String> { self.send(|r| Command::SetVolume(Track::Bgm, v, r)) }
    pub fn play_dialogue(&self, key: String, bytes: Vec<u8>) -> Result<(), String> {
        let playback_id = self.next_playback_id.fetch_add(1, Ordering::Relaxed);
        self.send(|r| Command::Play(Track::Dialogue, key.clone(), bytes, false, playback_id, r))?;
        self.mark_loaded(1, key)
    }
    pub fn stop_dialogue(&self) -> Result<(), String> { self.send(|r| Command::Stop(Track::Dialogue, r)) }
    pub fn set_dialogue_volume(&self, v: f32) -> Result<(), String> { self.send(|r| Command::SetVolume(Track::Dialogue, v, r)) }
    pub fn play_sfx(&self, key: String, bytes: Vec<u8>) -> Result<(), String> {
        let id = self.next_sfx_id.fetch_add(1, Ordering::Relaxed);
        let playback_id = self.next_playback_id.fetch_add(1, Ordering::Relaxed);
        self.send(|r| Command::Play(Track::Sfx(id), key.clone(), bytes, false, playback_id, r))?;
        self.mark_loaded(2, key)
    }
    pub fn stop_all_sfx(&self) -> Result<(), String> { self.send(|r| Command::Stop(Track::Sfx(0), r)) }
    pub fn set_sfx_volume(&self, v: f32) -> Result<(), String> { self.send(|r| Command::SetVolume(Track::Sfx(0), v, r)) }

    pub fn fade_play_bgm(&self, key: String, b: Vec<u8>, looping: bool, ms: u64, from: f32, to: f32) -> Result<(), String> {
        self.fade_play(Track::Bgm, key, b, looping, ms, from, to)
    }
    pub fn fade_play_dialogue(&self, key: String, b: Vec<u8>, ms: u64, from: f32, to: f32) -> Result<(), String> {
        self.fade_play(Track::Dialogue, key, b, false, ms, from, to)
    }
    pub fn fade_play_sfx(&self, key: String, b: Vec<u8>, ms: u64, from: f32, to: f32) -> Result<(), String> {
        let id = self.next_sfx_id.fetch_add(1, Ordering::Relaxed);
        self.fade_play(Track::Sfx(id), key, b, false, ms, from, to)
    }
    fn fade_play(&self, track: Track, key: String, bytes: Vec<u8>, looping: bool, ms: u64, from: f32, to: f32) -> Result<(), String> {
        validate_fade(ms, from, to)?;
        let category = match track { Track::Bgm => Some(0), Track::Dialogue => Some(1), Track::Sfx(_) => Some(2) };
        let playback_id = self.next_playback_id.fetch_add(1, Ordering::Relaxed);
        self.send(|r| Command::FadePlay(track, key.clone(), bytes, looping, playback_id, ms, from, to, r))?;
        if let Some(category) = category { self.mark_loaded(category, key)?; }
        Ok(())
    }
    pub fn fade_out_stop_bgm(&self, ms: u64, from: f32) -> Result<(), String> { self.fade_out(Track::Bgm, ms, from) }
    pub fn fade_out_stop_dialogue(&self, ms: u64, from: f32) -> Result<(), String> { self.fade_out(Track::Dialogue, ms, from) }
    fn fade_out(&self, track: Track, ms: u64, from: f32) -> Result<(), String> {
        validate_fade(ms, from, 0.0)?;
        self.send(|r| Command::FadeOut(track, ms, from, r))
    }
    pub fn pause_all(&self) -> Result<(), String> { self.send(Command::PauseAll) }
    pub fn resume_all(&self) -> Result<(), String> { self.send(Command::ResumeAll) }
    pub fn pause_bgm(&self) -> Result<(), String> { self.send(|r| Command::Pause(Track::Bgm, r)) }
    pub fn resume_bgm(&self) -> Result<(), String> { self.send(|r| Command::Resume(Track::Bgm, r)) }
    pub fn pause_dialogue(&self) -> Result<(), String> { self.send(|r| Command::Pause(Track::Dialogue, r)) }
    pub fn resume_dialogue(&self) -> Result<(), String> { self.send(|r| Command::Resume(Track::Dialogue, r)) }
    pub fn pause_all_sfx(&self) -> Result<(), String> { self.send(|r| Command::Pause(Track::Sfx(0), r)) }
    pub fn resume_all_sfx(&self) -> Result<(), String> { self.send(|r| Command::Resume(Track::Sfx(0), r)) }
    #[cfg_attr(not(mobile), allow(dead_code))]
    pub fn set_lifecycle_paused(&self, paused: bool) -> Result<(), String> { self.send(|r| Command::Lifecycle(paused, r)) }
}

fn validate_fade(ms: u64, from: f32, to: f32) -> Result<(), String> {
    if ms > 600_000 { return Err("fade duration must not exceed 600000 ms".into()); }
    if !from.is_finite() || !to.is_finite() || !(0.0..=1.0).contains(&from) || !(0.0..=1.0).contains(&to) {
        return Err("fade volume must be between 0 and 1".into());
    }
    Ok(())
}

fn linear_to_db(volume: f32) -> f32 {
    if volume <= 0.000_001 { -60.0 } else { 20.0 * volume.log10() }
}
fn tween(ms: u64) -> Tween { Tween { duration: Duration::from_millis(ms), ..Tween::default() } }

fn fade_shape(progress: f64) -> f64 {
    let t = progress.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fade_gain(from: f32, to: f32, progress: f64) -> f32 {
    let from = from.clamp(0.0, 1.0) as f64;
    let to = to.clamp(0.0, 1.0) as f64;
    (from + (to - from) * fade_shape(progress)) as f32
}

#[derive(Clone, Copy)]
struct Fade {
    from: f32,
    to: f32,
    started: Instant,
    duration: Duration,
    stop_when_done: bool,
}

impl Fade {
    fn progress(&self, now: Instant) -> f64 {
        let elapsed = now.saturating_duration_since(self.started).as_secs_f64();
        elapsed / self.duration.as_secs_f64().max(f64::EPSILON)
    }
}

struct Voice {
    handle: StaticSoundHandle,
    gain: f32,
    fade: Option<Fade>,
    key: String,
    playback_id: u64,
    track: AudioEventTrack,
    paused: bool,
    looping: bool,
    pending_stop_reason: Option<AudioEventReason>,
}

impl Voice {
    fn set_gain(&mut self, gain: f32, tween: Tween) {
        let gain = gain.clamp(0.0, 1.0);
        self.gain = gain;
        self.handle.set_volume(linear_to_db(gain), tween);
    }
}

fn advance_fade(voice: &mut Voice, now: Instant) -> bool {
    let Some(fade) = voice.fade else { return false };
    let progress = fade.progress(now);
    let finished = progress >= 1.0;
    let gain = if finished { fade.to } else { fade_gain(fade.from, fade.to, progress) };
    voice.set_gain(gain, tween(FADE_TWEEN_MS));
    if !finished { return false }
    voice.fade = None;
    if fade.stop_when_done {
        voice.handle.stop(Tween::default());
        return true;
    }
    false
}

fn is_releasable(state: PlaybackState) -> bool {
    matches!(state, PlaybackState::Stopped)
}

trait AudioOutputBackend {
    fn load(&mut self, track: Track, key: String, bytes: Vec<u8>) -> Result<(), String>;
    fn play(&mut self, track: Track, key: String, bytes: Vec<u8>, looping: bool, playback_id: u64, fade: Option<(u64, f32, f32)>) -> Result<(), String>;
    fn stop(&mut self, track: Track);
    fn set_volume(&mut self, track: Track, volume: f32);
    fn fade_out(&mut self, track: Track, ms: u64, from: f32);
    fn set_pause_all(&mut self, paused: bool);
    fn set_pause(&mut self, track: Track, paused: bool);
    fn set_lifecycle_paused(&mut self, paused: bool);
    fn needs_tick(&self) -> bool;
    fn emit_error(&self, track: Track, key: &str, playback_id: u64, message: String);
    fn tick(&mut self);
}

struct KiraBackend {
    app_handle: AppHandle,
    manager: AudioManager<DefaultBackend>,
    bgm: Option<Voice>,
    dialogue: Option<Voice>,
    sfx: Vec<(u64, Voice)>,
    retiring: Vec<Voice>,
    bgm_cache: HashMap<String, StaticSoundData>,
    dialogue_cache: HashMap<String, StaticSoundData>,
    sfx_cache: HashMap<String, StaticSoundData>,
    bgm_volume: f32,
    dialogue_volume: f32,
    sfx_volume: f32,
    paused_all: bool,
    paused_bgm: bool,
    paused_dialogue: bool,
    paused_sfx: bool,
    lifecycle_paused: bool,
    last_fade_tick: Instant,
}

impl KiraBackend {
    fn new(app_handle: AppHandle) -> Result<Self, String> {
        let manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())
            .map_err(|e| format!("audio device initialization failed: {e}"))?;
        Ok(Self {
            app_handle,
            manager, bgm: None, dialogue: None, sfx: Vec::new(), retiring: Vec::new(),
            bgm_cache: HashMap::new(), dialogue_cache: HashMap::new(), sfx_cache: HashMap::new(),
            bgm_volume: 1.0, dialogue_volume: 1.0, sfx_volume: 1.0,
            paused_all: false, paused_bgm: false, paused_dialogue: false,
            paused_sfx: false, lifecycle_paused: false,
            last_fade_tick: Instant::now(),
        })
    }

    fn load(&mut self, track: Track, key: String, bytes: Vec<u8>) -> Result<(), String> {
        if key.is_empty() { return Err("audio cache key is empty".into()); }
        if bytes.is_empty() { return Err("audio resource is empty".into()); }
        let data = StaticSoundData::from_cursor(Cursor::new(bytes))
            .map_err(|e| format!("audio decode failed: {e}"))?;
        match track {
            Track::Bgm => { self.bgm_cache.insert(key, data); }
            Track::Dialogue => { self.dialogue_cache.insert(key, data); }
            Track::Sfx(_) => { self.sfx_cache.insert(key, data); }
        }
        Ok(())
    }

    fn play(&mut self, track: Track, key: String, bytes: Vec<u8>, looping: bool, playback_id: u64, fade: Option<(u64, f32, f32)>) -> Result<(), String> {
        let base_volume = match track {
            Track::Bgm => self.bgm_volume,
            Track::Dialogue => self.dialogue_volume,
            Track::Sfx(_) => self.sfx_volume,
        };
        let event_track = match track {
            Track::Bgm => AudioEventTrack::Bgm,
            Track::Dialogue => AudioEventTrack::Dialogue,
            Track::Sfx(_) => AudioEventTrack::Sfx,
        };
        let cached = if key.is_empty() { None } else { match track {
            Track::Bgm => self.bgm_cache.get(&key),
            Track::Dialogue => self.dialogue_cache.get(&key),
            Track::Sfx(_) => self.sfx_cache.get(&key),
        }.cloned() };
        let data = match cached {
            Some(data) => data,
            None => {
                if bytes.is_empty() { return Err(format!("audio resource is not loaded: {key}")); }
                let data = StaticSoundData::from_cursor(Cursor::new(bytes))
                    .map_err(|e| format!("audio decode failed: {e}"))?;
                if !key.is_empty() { match track {
                    Track::Bgm => { self.bgm_cache.insert(key.clone(), data.clone()); }
                    Track::Dialogue => { self.dialogue_cache.insert(key.clone(), data.clone()); }
                    Track::Sfx(_) => { self.sfx_cache.insert(key.clone(), data.clone()); }
                }}
                data
            }
        };

        let start_gain = fade.map_or(base_volume, |(_, from, _)| clamp_volume(from));
        let mut data = data;
        data.settings.volume = linear_to_db(start_gain).into();
        data.settings.fade_in_tween = None;

        let mut handle = self.manager.play(data)
            .map_err(|e| format!("audio playback start failed: {e}"))?;
        if looping { handle.set_loop_region(0.0..); }

        let now = Instant::now();
        let mut voice = Voice {
            handle, gain: start_gain, fade: None, key: key.clone(), playback_id,
            track: event_track, paused: false, looping, pending_stop_reason: None,
        };
        if let Some((ms, from, to)) = fade {
            let (from, to) = (clamp_volume(from), clamp_volume(to));
            if ms == 0 {
                voice.set_gain(to, Tween::default());
            } else {
                voice.fade = Some(Fade {
                    from, to, started: now,
                    duration: Duration::from_millis(ms),
                    stop_when_done: false,
                });
            }
        }

        let replaced = match track {
            Track::Bgm => self.bgm.replace(voice),
            Track::Dialogue => self.dialogue.replace(voice),
            Track::Sfx(id) => { self.sfx.push((id, voice)); None }
        };
        if let Some(mut old) = replaced {
            match fade {
                Some((ms, _, _)) if ms > 0 => {
                    old.fade = Some(Fade {
                        from: old.gain, to: 0.0, started: now,
                        duration: Duration::from_millis(ms), stop_when_done: true,
                    });
                    old.pending_stop_reason = Some(AudioEventReason::Replaced);
                    self.emit(&old, AudioEventType::FadeStart, None);
                    self.retiring.push(old);
                }
                _ => {
                    old.handle.stop(Tween::default());
                    self.emit(&old, AudioEventType::Stop, Some(AudioEventReason::Replaced));
                }
            }
        }
        let app_handle = &self.app_handle;
        let emit_started = |current: &Voice| {
            Self::emit_to(app_handle, current, AudioEventType::Start, None);
            if current.fade.is_some() { Self::emit_to(app_handle, current, AudioEventType::FadeStart, None); }
        };
        match track {
            Track::Bgm => if let Some(current) = &self.bgm { emit_started(current); },
            Track::Dialogue => if let Some(current) = &self.dialogue { emit_started(current); },
            Track::Sfx(id) => if let Some((_, current)) = self.sfx.iter().find(|(instance_id, _)| *instance_id == id) { emit_started(current); },
        }
        // drop(emit_started);
        self.set_pause_flags();
        Ok(())
    }

    fn emit_to(app_handle: &AppHandle, voice: &Voice, event_type: AudioEventType, reason: Option<AudioEventReason>) {
        let event = AudioEvent {
            event_type, track: voice.track, key: voice.key.clone(),
            playback_id: voice.playback_id, timestamp: timestamp_ms(), reason, message: None,
        };
        if let Err(error) = app_handle.emit(AUDIO_EVENT_NAME, event) {
            eprintln!("[audio] failed to emit lifecycle event: {error}");
        }
    }

    fn emit(&self, voice: &Voice, event_type: AudioEventType, reason: Option<AudioEventReason>) {
        Self::emit_to(&self.app_handle, voice, event_type, reason);
    }

    fn emit_error_event(&self, track: Track, key: &str, playback_id: u64, message: String) {
        let event = AudioEvent {
            event_type: AudioEventType::Error,
            track: match track { Track::Bgm => AudioEventTrack::Bgm, Track::Dialogue => AudioEventTrack::Dialogue, Track::Sfx(_) => AudioEventTrack::Sfx },
            key: key.to_owned(), playback_id, timestamp: timestamp_ms(), reason: None,
            message: Some(message),
        };
        if let Err(error) = self.app_handle.emit(AUDIO_EVENT_NAME, event) {
            eprintln!("[audio] failed to emit error event: {error}");
        }
    }


    fn apply_voice_pause(app_handle: &AppHandle, voice: &mut Voice, paused: bool) {
        if voice.paused == paused { return; }
        voice.paused = paused;
        if paused {
            voice.handle.pause(Tween::default());
            Self::emit_to(app_handle, voice, AudioEventType::Pause, None);
        } else {
            voice.handle.resume(Tween::default());
            Self::emit_to(app_handle, voice, AudioEventType::Resume, None);
        }
    }

    fn set_volume(&mut self, track: Track, volume: f32) {
        let volume = clamp_volume(volume);
        match track {
            Track::Bgm => {
                self.bgm_volume = volume;
                if let Some(v) = &mut self.bgm { v.fade = None; v.set_gain(volume, Tween::default()); }
            }
            Track::Dialogue => {
                self.dialogue_volume = volume;
                if let Some(v) = &mut self.dialogue { v.fade = None; v.set_gain(volume, Tween::default()); }
            }
            Track::Sfx(_) => {
                self.sfx_volume = volume;
                for (_, v) in &mut self.sfx { v.fade = None; v.set_gain(volume, Tween::default()); }
            }
        }
    }

    fn stop(&mut self, track: Track) {
        match track {
            Track::Bgm => if let Some(mut v) = self.bgm.take() {
                v.handle.stop(Tween::default());
                self.emit(&v, AudioEventType::Stop, Some(AudioEventReason::Manual));
            },
            Track::Dialogue => if let Some(mut v) = self.dialogue.take() {
                v.handle.stop(Tween::default());
                self.emit(&v, AudioEventType::Stop, Some(AudioEventReason::Manual));
            },
            Track::Sfx(_) => {
                let app_handle = &self.app_handle;
                for (_, mut v) in self.sfx.drain(..) {
                    v.handle.stop(Tween::default());
                    Self::emit_to(app_handle, &v, AudioEventType::Stop, Some(AudioEventReason::Manual));
                }
            }
        }
    }

    fn fade_out(&mut self, track: Track, ms: u64, _from: f32) {
        if ms == 0 {
            let app_handle = &self.app_handle;
            match track {
                Track::Bgm => if let Some(mut v) = self.bgm.take() { v.handle.stop(Tween::default()); Self::emit_to(app_handle, &v, AudioEventType::Stop, Some(AudioEventReason::Fade)); },
                Track::Dialogue => if let Some(mut v) = self.dialogue.take() { v.handle.stop(Tween::default()); Self::emit_to(app_handle, &v, AudioEventType::Stop, Some(AudioEventReason::Fade)); },
                Track::Sfx(_) => for (_, mut v) in self.sfx.drain(..) { v.handle.stop(Tween::default()); Self::emit_to(app_handle, &v, AudioEventType::Stop, Some(AudioEventReason::Fade)); },
            }
            return;
        }
        let now = Instant::now();
        let duration = Duration::from_millis(ms);
        let fade_from_current = |voice: &mut Voice| {
            voice.fade = Some(Fade {
                from: voice.gain, to: 0.0, started: now, duration, stop_when_done: true,
            });
            voice.pending_stop_reason = Some(AudioEventReason::Fade);
        };
        match track {
            Track::Bgm => if let Some(v) = &mut self.bgm { fade_from_current(v); Self::emit_to(&self.app_handle, v, AudioEventType::FadeStart, None); },
            Track::Dialogue => if let Some(v) = &mut self.dialogue { fade_from_current(v); Self::emit_to(&self.app_handle, v, AudioEventType::FadeStart, None); },
            Track::Sfx(_) => for (_, v) in &mut self.sfx { fade_from_current(v); Self::emit_to(&self.app_handle, v, AudioEventType::FadeStart, None); }
        }
    }

    fn set_pause_flags(&mut self) {
        let all = self.paused_all || self.lifecycle_paused;
        let bgm_paused = all || self.paused_bgm;
        let dialogue_paused = all || self.paused_dialogue;
        let sfx_paused = all || self.paused_sfx;
        let app_handle = &self.app_handle;
        if let Some(v) = &mut self.bgm { Self::apply_voice_pause(app_handle, v, bgm_paused); }
        if let Some(v) = &mut self.dialogue { Self::apply_voice_pause(app_handle, v, dialogue_paused); }
        for (_, v) in &mut self.sfx { Self::apply_voice_pause(app_handle, v, sfx_paused); }
    }

    fn has_active_fade(&self) -> bool {
        self.bgm.as_ref().is_some_and(|v| v.fade.is_some())
            || self.dialogue.as_ref().is_some_and(|v| v.fade.is_some())
            || self.sfx.iter().any(|(_, v)| v.fade.is_some())
            || self.retiring.iter().any(|v| v.fade.is_some())
    }

    fn has_non_looping_voice(&self) -> bool {
        self.bgm.as_ref().is_some_and(|v| !v.looping)
            || self.dialogue.is_some()
            || !self.sfx.is_empty()
            || !self.retiring.is_empty()
    }

    fn finish_voice_to(app_handle: &AppHandle, voice: Voice) {
        if let Some(reason) = voice.pending_stop_reason {
            Self::emit_to(app_handle, &voice, AudioEventType::Stop, Some(reason));
        } else {
            Self::emit_to(app_handle, &voice, AudioEventType::End, Some(AudioEventReason::Natural));
        }
    }

    fn finish_voice(&self, voice: Voice) {
        Self::finish_voice_to(&self.app_handle, voice);
    }

    fn tick(&mut self) {
        let now = Instant::now();
        if now.saturating_duration_since(self.last_fade_tick)
            < Duration::from_millis(FADE_FRAME_MS.saturating_sub(4))
        { return; }
        self.last_fade_tick = now;

        let bgm_fade_end = self.bgm.as_ref().and_then(|v| v.fade).is_some_and(|f| f.progress(now) >= 1.0 && !f.stop_when_done);
        if self.bgm.as_mut().is_some_and(|v| advance_fade(v, now)) {
            if let Some(v) = self.bgm.take() { self.finish_voice(v); }
        } else if bgm_fade_end {
            if let Some(v) = &self.bgm { self.emit(v, AudioEventType::FadeEnd, None); }
        }
        let dialogue_fade_end = self.dialogue.as_ref().and_then(|v| v.fade).is_some_and(|f| f.progress(now) >= 1.0 && !f.stop_when_done);
        if self.dialogue.as_mut().is_some_and(|v| advance_fade(v, now)) {
            if let Some(v) = self.dialogue.take() { self.finish_voice(v); }
        } else if dialogue_fade_end {
            if let Some(v) = &self.dialogue { self.emit(v, AudioEventType::FadeEnd, None); }
        }
        let app_handle = &self.app_handle;
        let mut active_sfx = Vec::with_capacity(self.sfx.len());
        for (id, mut voice) in self.sfx.drain(..) {
            let fade_end = voice.fade.is_some_and(|f| f.progress(now) >= 1.0 && !f.stop_when_done);
            if advance_fade(&mut voice, now) {
                Self::finish_voice_to(app_handle, voice);
            } else if is_releasable(voice.handle.state()) {
                Self::finish_voice_to(app_handle, voice);
            } else {
                if fade_end { Self::emit_to(app_handle, &voice, AudioEventType::FadeEnd, None); }
                active_sfx.push((id, voice));
            }
        }
        self.sfx = active_sfx;

        let mut active_retiring = Vec::with_capacity(self.retiring.len());
        for mut voice in self.retiring.drain(..) {
            if advance_fade(&mut voice, now) {
                Self::finish_voice_to(app_handle, voice);
            } else if is_releasable(voice.handle.state()) {
                Self::finish_voice_to(app_handle, voice);
            } else {
                active_retiring.push(voice);
            }
        }
        self.retiring = active_retiring;

        if self.bgm.as_ref().is_some_and(|v| is_releasable(v.handle.state())) {
            if let Some(v) = self.bgm.take() { Self::finish_voice_to(app_handle, v); }
        }
        if self.dialogue.as_ref().is_some_and(|v| is_releasable(v.handle.state())) {
            if let Some(v) = self.dialogue.take() { Self::finish_voice_to(app_handle, v); }
        }
    }


}

impl AudioOutputBackend for KiraBackend {
    fn load(&mut self, track: Track, key: String, bytes: Vec<u8>) -> Result<(), String> { KiraBackend::load(self, track, key, bytes) }
    fn play(&mut self, track: Track, key: String, bytes: Vec<u8>, looping: bool, playback_id: u64, fade: Option<(u64, f32, f32)>) -> Result<(), String> { KiraBackend::play(self, track, key, bytes, looping, playback_id, fade) }
    fn stop(&mut self, track: Track) { KiraBackend::stop(self, track); }
    fn set_volume(&mut self, track: Track, volume: f32) { KiraBackend::set_volume(self, track, volume); }
    fn fade_out(&mut self, track: Track, ms: u64, from: f32) { KiraBackend::fade_out(self, track, ms, from); }
    fn set_pause_all(&mut self, paused: bool) { self.paused_all = paused; self.set_pause_flags(); }
    fn set_pause(&mut self, track: Track, paused: bool) {
        match track { Track::Bgm => self.paused_bgm = paused, Track::Dialogue => self.paused_dialogue = paused, Track::Sfx(_) => self.paused_sfx = paused }
        self.set_pause_flags();
    }
    fn set_lifecycle_paused(&mut self, paused: bool) { self.lifecycle_paused = paused; self.set_pause_flags(); }
    fn needs_tick(&self) -> bool { self.has_active_fade() || self.has_non_looping_voice() }
    fn emit_error(&self, track: Track, key: &str, playback_id: u64, message: String) {
        self.emit_error_event(track, key, playback_id, message);
    }
    fn tick(&mut self) { KiraBackend::tick(self); }
}

fn clamp_volume(v: f32) -> f32 { if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 } }

fn run_worker<B: AudioOutputBackend>(rx: Receiver<Command>, mut backend: B) {
    loop {
        backend.tick();
        let timeout = if backend.needs_tick() {
            Duration::from_millis(FADE_POLL_MS)
        } else {
            IDLE_POLL
        };
        match rx.recv_timeout(timeout) {
            Ok(command) => handle_command(&mut backend, command),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn handle_command<B: AudioOutputBackend>(backend: &mut B, command: Command) {
    let (reply, result, error_context) = match command {
        Command::Load(track, key, bytes, reply) => {
            let result = backend.load(track, key.clone(), bytes);
            (reply, result, Some((track, key, 0)))
        }
        Command::Play(track, key, bytes, looping, playback_id, reply) => {
            let result = backend.play(track, key.clone(), bytes, looping, playback_id, None);
            (reply, result, Some((track, key, playback_id)))
        }
        Command::Stop(track, reply) => { backend.stop(track); (reply, Ok(()), None) },
        Command::SetVolume(track, volume, reply) => { backend.set_volume(track, volume); (reply, Ok(()), None) },
        Command::FadePlay(track, key, bytes, looping, playback_id, ms, from, to, reply) => {
            let result = backend.play(track, key.clone(), bytes, looping, playback_id, Some((ms, from, to)));
            (reply, result, Some((track, key, playback_id)))
        }
        Command::FadeOut(track, ms, from, reply) => { backend.fade_out(track, ms, from); (reply, Ok(()), None) },
        Command::PauseAll(reply) => { backend.set_pause_all(true); (reply, Ok(()), None) },
        Command::ResumeAll(reply) => { backend.set_pause_all(false); (reply, Ok(()), None) },
        Command::Pause(track, reply) => { backend.set_pause(track, true); (reply, Ok(()), None) },
        Command::Resume(track, reply) => { backend.set_pause(track, false); (reply, Ok(()), None) },
        Command::Lifecycle(paused, reply) => { backend.set_lifecycle_paused(paused); (reply, Ok(()), None) }
    };
    if let (Err(error), Some((track, key, playback_id))) = (&result, error_context) {
        backend.emit_error(track, &key, playback_id, error.clone());
    }
    let _ = reply.send(result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_stopped_sfx_handles_are_released() {
        assert!(is_releasable(PlaybackState::Stopped));
        for state in [
            PlaybackState::Playing,
            PlaybackState::Pausing,
            PlaybackState::Paused,
            PlaybackState::WaitingToResume,
            PlaybackState::Resuming,
            PlaybackState::Stopping,
        ] {
            assert!(!is_releasable(state), "{state:?} must stay alive");
        }
    }

    #[test]
    fn endpoints_are_exact() {
        assert_eq!(fade_gain(0.0, 1.0, 0.0), 0.0);
        assert_eq!(fade_gain(0.0, 1.0, 1.0), 1.0);
        assert_eq!(fade_gain(1.0, 0.0, 0.0), 1.0);
        assert_eq!(fade_gain(1.0, 0.0, 1.0), 0.0);
        assert!((fade_gain(0.3, 0.8, 0.0) - 0.3).abs() < 1e-6);
        assert!((fade_gain(0.3, 0.8, 1.0) - 0.8).abs() < 1e-6);
    }

    #[test]
    fn curve_is_monotonic_and_eased() {
        let mut previous = fade_gain(0.0, 1.0, 0.0);
        for step in 1..=1000 {
            let gain = fade_gain(0.0, 1.0, step as f64 / 1000.0);
            assert!(gain >= previous, "fade-in must never go backwards");
            previous = gain;
        }
        assert!(fade_gain(0.0, 1.0, 0.01) < 0.001);
        assert!(1.0 - fade_gain(0.0, 1.0, 0.99) < 0.001);
    }

    #[test]
    fn crossfade_pair_keeps_a_constant_sum() {
        for step in 0..=100 {
            let p = step as f64 / 100.0;
            let out = fade_gain(1.0, 0.0, p);
            let new = fade_gain(0.0, 1.0, p);
            assert!((out + new - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn fade_curve_table() {
        let duration_ms: u64 = 1000;
        let (from, to) = (0.0_f32, 1.0_f32);
        let frames = duration_ms / FADE_FRAME_MS;
        let mut csv = String::from("time_ms,progress,new_amplitude,new_db,old_kira_amplitude,old_kira_db\n");
        for frame in 0..=frames {
            let t_ms = frame * FADE_FRAME_MS;
            let progress = (t_ms as f64 / duration_ms as f64).min(1.0);
            let amplification = fade_gain(from, to, progress);
            let old_db = -60.0 + 60.0 * progress;
            let old_amplitude = 10f64.powf(old_db / 20.0);
            csv.push_str(&format!(
                "{t_ms},{progress:.3},{amplification:.5},{:.2},{old_amplitude:.5},{old_db:.1}\n",
                linear_to_db(amplification)
            ));
        }
        println!("{csv}");
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("fade_curve.csv");
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        std::fs::write(&path, &csv).ok();
        println!("wrote {}", path.display());
    }
}
