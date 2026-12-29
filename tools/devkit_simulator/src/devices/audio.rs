/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The audio output of driver_sim_audio, which plays blocks from memory.
 */

use std::sync::{Arc, Mutex};

use devkit_console_protocol::wire::MAX_ANSWER;

use super::audio_protocol as protocol;
use crate::bus::{Device, Line};
use crate::clock::{Clock, FOREVER, Waiter};
use crate::memory::Memory;
use crate::part::{Answer, Board, Call, Command, Part};

const ENABLE: u32 = protocol::ENABLE as u32;
const EVENTS: u32 = protocol::EVENTS as u32;
const RATE: u32 = protocol::RATE as u32;
const BITS: u32 = protocol::BITS as u32;
const CHANNELS: u32 = protocol::CHANNELS as u32;
const BUFFER: u32 = protocol::BUFFER as u32;
const BLOCK_BYTES: u32 = protocol::BLOCK_BYTES as u32;
const BLOCKS: u32 = protocol::BLOCKS as u32;
const PLAY: u32 = protocol::PLAY as u32;
const PLAYED: u32 = protocol::PLAYED as u32;
const GAIN: u32 = protocol::GAIN as u32;
const MUTED: u32 = protocol::MUTED as u32;
const SILENT: u32 = protocol::SILENT as u32;
const OUTPUTS: u32 = protocol::OUTPUTS as u32;
const HEADPHONE: u32 = protocol::HEADPHONE as u32;

/// From silence to 0 dB.
const FADE_SECONDS: f64 = 0.01;
const WAV_HEADER: usize = 44;
/// The text of the answer needs some, too.
const MAX_RECORDING: usize = MAX_ANSWER - 0x1000;

/// Of PCM: interleaved, little-endian, without gaps.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Format {
    pub rate: u32,
    /// Of a sample: 16, 24 or 32.
    pub bits: u8,
    pub channels: u8,
}

impl Format {
    fn new(rate: u32, bits: u32, channels: u32) -> Option<Self> {
        let is_known = rate != 0 && matches!(bits, 16 | 24 | 32) && matches!(channels, 1..=8);
        is_known.then_some(Self { rate, bits: bits as u8, channels: channels as u8 })
    }

    fn sample_bytes(&self) -> usize {
        self.bits as usize / 8
    }

    pub fn frame_bytes(&self) -> usize {
        self.sample_bytes() * self.channels as usize
    }
}

/// What of the board is heard.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Heard {
    pub speaker: bool,
    pub headphone: bool,
}

/// Gets each block as it starts, as it is heard.
pub type Listener = Box<dyn FnMut(&Format, &[u8]) + Send>;

/// Of what was heard while the device played.
#[derive(Default)]
struct Recording {
    format: Option<Format>,
    data: Vec<u8>,
    problem: Option<&'static str>,
}

impl Recording {
    fn add(&mut self, format: &Format, block: &[u8]) {
        if self.problem.is_some() {
            return;
        }
        if *self.format.get_or_insert(*format) != *format {
            self.problem = Some("the format of the sound changed");
        } else if WAV_HEADER + self.data.len() + block.len() > MAX_RECORDING {
            self.problem = Some("there was more sound than fits in an answer, which is 16 MB");
        } else {
            self.data.extend(block);
        }
    }

    fn answer(self) -> Result<Answer, String> {
        if let Some(problem) = self.problem {
            return Err(problem.into());
        }
        let format = self.format.ok_or("the program played nothing")?;
        let seconds = (self.data.len() / format.frame_bytes()) as f64 / f64::from(format.rate);
        let Format { rate, bits, channels } = format;
        let text = format!("{seconds:.3} s, {rate} Hz, {bits} bits, channels: {channels}");
        Ok(Answer { text, data: wav(&format, &self.data) })
    }
}

fn wav(format: &Format, data: &[u8]) -> Vec<u8> {
    let frame = format.frame_bytes() as u32;
    let padding = data.len() % 2;
    let mut file = Vec::with_capacity(WAV_HEADER + data.len() + padding);
    file.extend(b"RIFF");
    file.extend(((WAV_HEADER - 8 + data.len() + padding) as u32).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(u16::from(format.channels).to_le_bytes());
    file.extend(format.rate.to_le_bytes());
    file.extend((format.rate * frame).to_le_bytes());
    file.extend((frame as u16).to_le_bytes());
    file.extend(u16::from(format.bits).to_le_bytes());
    file.extend(b"data");
    file.extend((data.len() as u32).to_le_bytes());
    file.extend(data);
    file.resize(file.len() + padding, 0);
    file
}

/// What stays across resets.
#[derive(Default)]
struct User {
    has_headphone: Mutex<bool>,
    recording: Mutex<Option<Recording>>,
    listener: Mutex<Option<Listener>>,
}

#[derive(Default)]
pub struct Audio {
    user: Arc<User>,
    player: Mutex<Option<Arc<Player>>>,
}

impl Audio {
    /// Or takes them out.
    pub fn insert_headphone(&self, is_inserted: bool) {
        let player = self.player.lock().unwrap();
        let mut has_headphone = self.user.has_headphone.lock().unwrap();
        if *has_headphone != is_inserted {
            *has_headphone = is_inserted;
            if let Some(player) = &*player {
                player.change_headphone(is_inserted);
            }
        }
    }

    pub fn has_headphone(&self) -> bool {
        *self.user.has_headphone.lock().unwrap()
    }

    /// In place of the one before. It is called on the thread of the device.
    pub fn set_listener(&self, listener: Option<Listener>) {
        *self.user.listener.lock().unwrap() = listener;
    }

    /// Whether the last program that started has set it up.
    pub fn is_used(&self) -> bool {
        self.player.lock().unwrap().as_ref().is_some_and(|player| player.state.lock().unwrap().is_enabled)
    }

    /// Nothing while the device does not play or is muted.
    pub fn heard(&self) -> Heard {
        let player = self.player.lock().unwrap();
        player.as_ref().map_or(Heard::default(), |player| {
            let state = player.state.lock().unwrap();
            if state.play.is_some() && !state.is_muted { state.heard() } else { Heard::default() }
        })
    }

    fn start_recording(&self) -> Result<(), String> {
        let mut recording = self.user.recording.lock().unwrap();
        if recording.is_some() {
            return Err("it records already".into());
        }
        *recording = Some(Recording::default());
        Ok(())
    }

    fn stop_recording(&self) -> Result<Answer, String> {
        self.user.recording.lock().unwrap().take().ok_or("it does not record")?.answer()
    }
}

impl Part for Audio {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        let mut last = self.player.lock().unwrap();
        let player = Arc::new(Player::new(board, self.user.clone()));
        *last = Some(player.clone());
        Ok(player)
    }

    fn commands(&self) -> &'static [Command] {
        &[
            Command {
                name: "headphone_insert",
                arguments: &[],
                data: None,
                about: "Puts headphones in the jack.",
            },
            Command {
                name: "headphone_remove",
                arguments: &[],
                data: None,
                about: "Takes the headphones out of the jack.",
            },
            Command {
                name: "record_start",
                arguments: &[],
                data: None,
                about: "Records what is heard from now on, while the program plays.",
            },
            Command {
                name: "record_stop",
                arguments: &[],
                data: Some("audio/wav"),
                about: "Answers what was recorded, with how long it is and its format.",
            },
        ]
    }

    fn execute(&self, call: &Call) -> Result<Answer, String> {
        match &call.name[..] {
            "headphone_insert" => self.insert_headphone(true),
            "headphone_remove" => self.insert_headphone(false),
            "record_start" => self.start_recording()?,
            "record_stop" => return self.stop_recording(),
            _ => return Err(format!("the audio output does not take `{call}`")),
        }
        Ok(Answer::default())
    }
}

/// What plays, from `PLAY` on.
#[derive(Clone)]
struct Play {
    format: Format,
    buffer: u32,
    block_bytes: u32,
    blocks: u32,
    /// When the first block started, if the host was never too late.
    start: u64,
    /// How many blocks started.
    count: u64,
}

impl Play {
    fn after(&self, blocks: u64) -> u64 {
        let frames = blocks * u64::from(self.block_bytes) / self.format.frame_bytes() as u64;
        (u128::from(frames) * 1_000_000 / u128::from(self.format.rate)) as u64
    }

    /// When the next block starts.
    fn due(&self) -> u64 {
        self.start + self.after(self.count)
    }

    fn address(&self) -> u32 {
        self.buffer + (self.count % u64::from(self.blocks)) as u32 * self.block_bytes
    }
}

#[derive(Default)]
struct State {
    is_enabled: bool,
    events: u32,
    rate: u32,
    bits: u32,
    channels: u32,
    buffer: u32,
    block_bytes: u32,
    blocks: u32,
    play: Option<Play>,
    played: Option<u32>,
    gain_db: f32,
    is_muted: bool,
    outputs: u32,
    has_headphone: bool,
    /// What samples are multiplied by, on its way to what it should be.
    level: f64,
    /// Whether the blocks that are over ended in silence.
    is_silent: bool,
    stop: bool,
}

impl State {
    fn heard(&self) -> Heard {
        Heard {
            speaker: self.outputs & protocol::OUTPUT_SPEAKER != 0,
            headphone: self.outputs & protocol::OUTPUT_HEADPHONE != 0 && self.has_headphone,
        }
    }

    fn wanted_level(&self) -> f64 {
        if self.is_muted || self.heard() == Heard::default() {
            return 0.0;
        }
        10f64.powf(f64::from(self.gain_db) / 20.0)
    }

    fn fade(&mut self, format: &Format, block: &mut [u8]) {
        let (wanted, step) = (self.wanted_level(), 1.0 / (FADE_SECONDS * f64::from(format.rate)));
        for frame in block.chunks_exact_mut(format.frame_bytes()) {
            self.level += (wanted - self.level).clamp(-step, step);
            if self.level != 1.0 {
                frame.chunks_exact_mut(format.sample_bytes()).for_each(|sample| scale(sample, self.level));
            }
        }
    }
}

fn scale(sample: &mut [u8], level: f64) {
    let mut word = [0; 4];
    let unused = 4 - sample.len();
    word[unused..].copy_from_slice(sample);
    let value = i32::from_le_bytes(word) >> (8 * unused);
    let scaled = (f64::from(value) * level).round() as i32;
    sample.copy_from_slice(&scaled.to_le_bytes()[..sample.len()]);
}

struct Player {
    memory: Arc<Memory>,
    clock: Arc<Clock>,
    line: Box<dyn Line>,
    user: Arc<User>,
    state: Mutex<State>,
    waiter: Waiter,
}

impl Player {
    fn new(board: Board, user: Arc<User>) -> Self {
        let Board { memory, clock, line } = board;
        let has_headphone = *user.has_headphone.lock().unwrap();
        let state = Mutex::new(State { has_headphone, is_silent: true, ..State::default() });
        Self { waiter: Waiter::new(clock.clone()), memory, clock, line, user, state }
    }

    fn change_headphone(&self, is_inserted: bool) {
        let mut state = self.state.lock().unwrap();
        state.has_headphone = is_inserted;
        self.tell(&mut state, protocol::EVENT_HEADPHONE);
    }

    fn tell(&self, state: &mut State, event: u32) {
        state.events |= event;
        self.line.set(state.events != 0);
    }

    fn play(&self, state: &mut State) -> Option<()> {
        let format = Format::new(state.rate, state.bits, state.channels)?;
        let State { buffer, block_bytes, blocks, .. } = *state;
        let is_whole = block_bytes != 0 && (block_bytes as usize).is_multiple_of(format.frame_bytes());
        if !is_whole || blocks == 0 {
            return None;
        }
        self.memory.find(buffer, (block_bytes as usize).checked_mul(blocks as usize)?)?;
        let start = self.clock.now();
        state.play = Some(Play { format, buffer, block_bytes, blocks, start, count: 0 });
        state.played = None;
        state.level = 0.0;
        state.is_silent = true;
        self.waiter.wake();
        Some(())
    }

    fn halt(&self, state: &mut State) {
        state.play = None;
        state.events &= !protocol::EVENT_PLAYED;
        self.tell(state, 0);
    }

    /// Ends the block before, and returns the next one as it is heard.
    fn start_block(&self, state: &mut State, now: u64) -> Option<(Format, Vec<u8>)> {
        let play = state.play.as_mut()?;
        let last = play.count.checked_sub(1).map(|last| (last % u64::from(play.blocks)) as u32);
        // Blocks that the host was a little late for follow at once.
        let late = now - play.due();
        if late > play.after(play.blocks.into()) {
            play.start += late;
        }
        let (format, address) = (play.format, play.address());
        let mut block = vec![0; play.block_bytes as usize];
        self.memory.read(address, &mut block)?;
        play.count += 1;
        state.is_silent = state.level == 0.0;
        state.fade(&format, &mut block);
        if last.is_some() {
            state.played = last;
            self.tell(state, protocol::EVENT_PLAYED);
        }
        Some((format, block))
    }

    fn send(&self, format: &Format, block: &[u8]) {
        if let Some(recording) = &mut *self.user.recording.lock().unwrap() {
            recording.add(format, block);
        }
        if let Some(listener) = &mut *self.user.listener.lock().unwrap() {
            listener(format, block);
        }
    }
}

impl Device for Player {
    fn read(&self, offset: u32) -> Option<u32> {
        let state = self.state.lock().unwrap();
        match offset {
            EVENTS => Some(state.events),
            PLAYED => Some(state.played.unwrap_or(protocol::NO_BLOCK)),
            SILENT => Some((state.play.is_none() || state.is_silent).into()),
            HEADPHONE => Some(state.has_headphone.into()),
            _ => None,
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        let state = &mut *self.state.lock().unwrap();
        match offset {
            ENABLE => state.is_enabled = value & 1 != 0,
            EVENTS => {
                state.events &= !value;
                self.tell(state, 0);
            }
            RATE => state.rate = value,
            BITS => state.bits = value,
            CHANNELS => state.channels = value,
            BUFFER => state.buffer = value,
            BLOCK_BYTES => state.block_bytes = value,
            BLOCKS => state.blocks = value,
            PLAY if value & 1 != 0 => self.play(state)?,
            PLAY => self.halt(state),
            GAIN => state.gain_db = Some(f32::from_bits(value)).filter(|db| db.is_finite() && *db <= 0.0)?,
            MUTED => state.is_muted = value & 1 != 0,
            OUTPUTS => state.outputs = value,
            _ => return None,
        }
        Some(())
    }

    /// Starts block after block while it plays.
    fn run(&self) {
        loop {
            let mut state = self.state.lock().unwrap();
            if state.stop {
                return;
            }
            let due = state.play.as_ref().map_or(FOREVER, Play::due);
            let now = self.clock.now();
            if now < due {
                self.waiter.wait(state, due);
                continue;
            }
            let block = self.start_block(&mut state, now);
            drop(state);
            if let Some((format, block)) = block {
                self.send(&format, &block);
            }
        }
    }

    fn stop(&self) {
        self.state.lock().unwrap().stop = true;
        self.waiter.wake();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Sender, channel};
    use std::thread;
    use std::time::Duration;

    use super::*;

    const RAM: u32 = 0x8000_0000;
    const STEREO: Format = Format { rate: 1000, bits: 16, channels: 2 };

    struct TestLine(Sender<bool>);

    impl Line for TestLine {
        fn set(&self, on: bool) {
            let _ = self.0.send(on);
        }
    }

    fn execute(audio: &Audio, name: &str) -> Result<Answer, String> {
        audio.execute(&Call::new(name, vec![]))
    }

    fn start(audio: &Audio, line: Sender<bool>) -> (Arc<Memory>, Arc<dyn Device>) {
        let mut memory = Memory::new();
        memory.add(RAM, 0x1000, true).unwrap();
        let memory = Arc::new(memory);
        let board = Board { memory: memory.clone(), clock: Arc::default(), line: Box::new(TestLine(line)) };
        (memory, audio.start(board).unwrap())
    }

    /// Two blocks of 20 frames at 1 kHz.
    fn set_up(device: &dyn Device) {
        let registers = [(ENABLE, 1), (RATE, 1000), (BITS, 16), (CHANNELS, 2), (BUFFER, RAM), (BLOCK_BYTES, 80)];
        registers.into_iter().chain([(BLOCKS, 2)]).for_each(|(register, value)| {
            device.write(register, value).unwrap();
        });
    }

    fn samples(data: &[u8]) -> Vec<i16> {
        data.as_chunks().0.iter().map(|sample| i16::from_le_bytes(*sample)).collect()
    }

    /// The next block, `late` microseconds after it is due.
    fn next_block(audio: &Audio, late: u64) -> Vec<i16> {
        let player = audio.player.lock().unwrap().clone().unwrap();
        let mut state = player.state.lock().unwrap();
        let due = state.play.as_ref().unwrap().due();
        samples(&player.start_block(&mut state, due + late).unwrap().1)
    }

    #[test]
    fn blocks_are_played_over_and_over() {
        let (audio, (sender, line)) = (Audio::default(), channel());
        let (memory, device) = start(&audio, sender);
        set_up(&*device);
        memory.write(RAM, &[1000i16.to_le_bytes(); 40].concat()).unwrap();
        memory.write(RAM + 80, &[2000i16.to_le_bytes(); 40].concat()).unwrap();
        device.write(OUTPUTS, protocol::OUTPUT_SPEAKER).unwrap();
        assert_eq!((device.read(SILENT), audio.heard()), (Some(1), Heard::default()));
        device.write(PLAY, 1).unwrap();
        assert_eq!(audio.heard(), Heard { speaker: true, headphone: false });

        // Fades in, both channels alike.
        let first = next_block(&audio, 0);
        assert_eq!((&first[..4], first[18], first[39]), (&[100, 100, 200, 200][..], 1000, 1000));
        assert_eq!((device.read(PLAYED), line.try_recv().is_err()), (Some(protocol::NO_BLOCK), true));
        for (played, sample) in [(0, 2000), (1, 1000), (0, 2000)] {
            assert_eq!(next_block(&audio, 0), [sample; 40]);
            assert_eq!((device.read(PLAYED), line.try_recv()), (Some(played), Ok(true)));
            device.write(EVENTS, protocol::EVENT_PLAYED).unwrap();
            assert_eq!(line.try_recv(), Ok(false));
        }

        device.write(MUTED, 1).unwrap();
        assert_eq!((audio.heard(), device.read(SILENT)), (Heard::default(), Some(0)));
        let last = next_block(&audio, 0);
        assert_eq!((last[0], last[39], device.read(SILENT)), (900, 0, Some(0)));
        assert_eq!((next_block(&audio, 0), device.read(SILENT)), (vec![0; 40], Some(1)));
        device.write(PLAY, 0).unwrap();
        assert_eq!((device.read(EVENTS), device.read(PLAY)), (Some(0), None));
    }

    #[test]
    fn a_host_that_is_far_too_late_does_not_catch_up() {
        let audio = Audio::default();
        let (_, device) = start(&audio, channel().0);
        set_up(&*device);
        device.write(PLAY, 1).unwrap();
        let start = || audio.player.lock().unwrap().as_ref().unwrap().state.lock().unwrap().play.clone().unwrap().start;
        let first = start();
        next_block(&audio, 40_000);
        assert_eq!(start(), first);
        next_block(&audio, 40_001);
        assert_eq!(start(), first + 40_001);
    }

    #[test]
    fn a_listener_gets_the_blocks_as_they_start() {
        let (audio, (heard, blocks)) = (Audio::default(), channel());
        let (_, device) = start(&audio, channel().0);
        audio.set_listener(Some(Box::new(move |format, block| {
            let _ = heard.send((*format, block.len()));
        })));
        set_up(&*device);
        device.write(PLAY, 1).unwrap();
        let heard = thread::scope(|scope| {
            scope.spawn(|| device.run());
            let heard = [(); 3].map(|()| blocks.recv_timeout(Duration::from_secs(20)));
            device.stop();
            heard
        });
        assert_eq!(heard, [Ok((STEREO, 80)); 3]);
    }

    #[test]
    fn headphones_are_heard_while_they_are_in_the_jack() {
        let (audio, (sender, line)) = (Audio::default(), channel());
        let (_, device) = start(&audio, sender.clone());
        set_up(&*device);
        device.write(OUTPUTS, protocol::OUTPUT_HEADPHONE).unwrap();
        device.write(PLAY, 1).unwrap();
        assert_eq!((audio.heard(), device.read(HEADPHONE)), (Heard::default(), Some(0)));
        execute(&audio, "headphone_insert").unwrap();
        assert!(line.recv().unwrap());
        assert_eq!(device.read(EVENTS), Some(protocol::EVENT_HEADPHONE));
        assert_eq!((audio.heard().headphone, device.read(HEADPHONE)), (true, Some(1)));
        // They stay there across a reset.
        let (_, device) = start(&audio, sender);
        assert_eq!((device.read(HEADPHONE), device.read(EVENTS)), (Some(1), Some(0)));
        execute(&audio, "headphone_remove").unwrap();
        assert_eq!((device.read(HEADPHONE), audio.has_headphone()), (Some(0), false));
    }

    #[test]
    fn what_was_heard_is_recorded() {
        let audio = Audio::default();
        let record = |blocks: &[(Format, &[u8])]| {
            execute(&audio, "record_start").unwrap();
            for (format, block) in blocks {
                audio.user.recording.lock().unwrap().as_mut().unwrap().add(format, block);
            }
            execute(&audio, "record_stop")
        };
        assert_eq!(execute(&audio, "record_stop"), Err("it does not record".into()));
        assert_eq!(record(&[]), Err("the program played nothing".into()));
        let mono = Format { rate: 8000, bits: 24, channels: 1 };
        assert_eq!(record(&[(STEREO, &[0; 4]), (mono, &[0; 3])]), Err("the format of the sound changed".into()));
        assert!(record(&[(STEREO, &vec![0; MAX_RECORDING])]).is_err());

        let answer = record(&[(mono, &[1, 2, 3]), (mono, &[4, 5, 6, 7, 8, 9])]).unwrap();
        assert_eq!(answer.text, "0.000 s, 8000 Hz, 24 bits, channels: 1");
        let file = answer.data;
        assert_eq!((&file[..4], &file[4..8], &file[8..16]), (&b"RIFF"[..], &46u32.to_le_bytes()[..], &b"WAVEfmt "[..]));
        assert_eq!(file[24..28], 8000u32.to_le_bytes());
        assert_eq!(file[28..32], 24_000u32.to_le_bytes());
        assert_eq!((&file[36..40], &file[40..44]), (&b"data"[..], &9u32.to_le_bytes()[..]));
        assert_eq!(file[44..], [1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);

        execute(&audio, "record_start").unwrap();
        assert_eq!(execute(&audio, "record_start"), Err("it records already".into()));
    }

    #[test]
    fn samples_keep_their_sign_and_size() {
        for (sample, expected) in [
            (&(-1000i16).to_le_bytes()[..], &(-500i16).to_le_bytes()[..]),
            (&(-1_000_000i32).to_le_bytes()[..3], &(-500_000i32).to_le_bytes()[..3]),
            (&i32::MIN.to_le_bytes(), &(i32::MIN / 2).to_le_bytes()),
        ] {
            let mut scaled = sample.to_vec();
            scale(&mut scaled, 0.5);
            assert_eq!(scaled, expected);
        }
    }

    #[test]
    fn what_it_plays_has_to_be_in_memory() {
        let audio = Audio::default();
        let (_, device) = start(&audio, channel().0);
        assert_eq!(device.write(PLAY, 1), None);
        set_up(&*device);
        for (register, wrong, right) in
            [(BITS, 8, 16), (CHANNELS, 0, 2), (BLOCK_BYTES, 82, 80), (BLOCKS, 0, 2), (BUFFER, RAM + 0xff0, RAM)]
        {
            device.write(register, wrong).unwrap();
            assert_eq!(device.write(PLAY, 1), None);
            device.write(register, right).unwrap();
        }
        assert_eq!(device.write(PLAY, 1), Some(()));
    }
}
