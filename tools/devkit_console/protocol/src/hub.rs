/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Shares a program with other processes, through a Unix socket: all of them see
 * what it sends, and what they send to it comes one after another.
 */

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::Write;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use crate::call::Call;
use crate::packet;
use crate::wire::{Answer, Event, Lock, MAX_ANSWER, Port, Request};

/// Of events that are kept for a client that is slow.
const QUEUE_BYTES: usize = 16 << 20;
const END_TIMEOUT: Duration = Duration::from_secs(1);

/// What the hub shares. Its events go to `Hub::publish`.
pub trait Machine: Send + Sync {
    /// Somebody wants to see what the program sends. Returns once that comes,
    /// or if it has to be waited for.
    fn open(&self) -> Result<(), String> {
        Ok(())
    }

    fn input(&self, bytes: &[u8]) -> Result<(), String>;

    /// Carries out a command, and returns its answer. Called on one thread.
    /// Without a name, there is nothing to do.
    fn execute(&self, call: &Call) -> Result<Answer, String>;

    /// Carries out a command while `execute` runs that of another client, on the
    /// thread of its own client. `None` if it has to wait for that.
    fn execute_meanwhile(&self, _call: &Call) -> Option<Result<Answer, String>> {
        None
    }

    /// Several commands follow, up to `end_script`, which comes on the thread
    /// of `execute`.
    fn begin_script(&self) {}

    fn end_script(&self) {}

    /// Somebody else writes to the flash or resets the board until `end_flash`, and with `close`
    /// uses the port for it.
    fn begin_flash(&self, close: bool) -> Result<(), String>;

    fn end_flash(&self);

    /// A client is ready for what the program sends from its start on.
    fn start(&self) {}

    /// A client asked for the end, or the last one is gone and the hub ends
    /// with it. Ends an `execute` that runs.
    fn quit(&self);
}

type Encoded = Arc<[u8]>;

fn encode(event: &Event) -> Encoded {
    let mut bytes = Vec::new();
    // A vector takes everything.
    let _ = event.write(&mut bytes);
    bytes.into()
}

#[derive(Default)]
struct Queue {
    events: VecDeque<Encoded>,
    bytes: usize,
    lost: u32,
    is_closed: bool,
    /// After it is closed: nothing more is written.
    is_sent: bool,
}

#[derive(Default)]
struct Outbox {
    queue: Mutex<Queue>,
    changed: Condvar,
}

impl Outbox {
    fn push(&self, event: Encoded, may_drop: bool) {
        let mut queue = self.queue.lock().unwrap();
        if may_drop && queue.bytes + event.len() > QUEUE_BYTES {
            queue.lost += 1;
            return;
        }
        let lost = std::mem::take(&mut queue.lost);
        let notice = (lost != 0).then(|| encode(&Event::Lost(lost)));
        for event in notice.into_iter().chain([event]) {
            queue.bytes += event.len();
            queue.events.push_back(event);
        }
        self.changed.notify_all();
    }

    fn close(&self) {
        self.queue.lock().unwrap().is_closed = true;
        self.changed.notify_all();
    }

    /// `None` once it is closed and empty.
    fn pop(&self) -> Option<Encoded> {
        let queue = self.queue.lock().unwrap();
        let mut queue = self.changed.wait_while(queue, |q| q.events.is_empty() && !q.is_closed).unwrap();
        let event = queue.events.pop_front()?;
        queue.bytes -= event.len();
        Some(event)
    }
}

struct Client {
    outbox: Arc<Outbox>,
    is_subscribed: bool,
}

enum Job {
    Command { client: u64, id: u32, call: Call },
    EndScript,
}

/// Of a lock that is waited for.
struct Waiting {
    client: u64,
    id: u32,
    lock: Lock,
}

struct State {
    clients: HashMap<u64, Client>,
    next_client: u64,
    port: Option<Port>,
    /// The last one, which tells what the program is that runs.
    status: Option<Encoded>,
    owner: Option<(u64, Lock)>,
    waiting: VecDeque<Waiting>,
    jobs: VecDeque<Job>,
    /// The client whose command runs.
    running: Option<u64>,
    is_closing: bool,
}

pub struct Hub {
    description: String,
    /// The hub is over once its last client is gone.
    ends_with_clients: bool,
    state: Mutex<State>,
    changed: Condvar,
}

impl Hub {
    pub fn new(description: &str, ends_with_clients: bool) -> Arc<Self> {
        Arc::new(Self {
            description: description.into(),
            ends_with_clients,
            state: Mutex::new(State {
                clients: HashMap::new(),
                next_client: 0,
                port: None,
                status: None,
                owner: None,
                waiting: VecDeque::new(),
                jobs: VecDeque::new(),
                running: None,
                is_closing: false,
            }),
            changed: Condvar::new(),
        })
    }

    /// Lets clients in from now on, on threads that run until the process ends.
    /// The socket is removed once what this returns is dropped.
    pub fn serve(self: &Arc<Self>, socket: Socket, machine: Arc<dyn Machine>) -> Result<Socket, String> {
        let listener = socket.listener.try_clone().map_err(|e| e.to_string())?;
        thread::spawn({
            let (hub, machine) = (self.clone(), machine.clone());
            move || hub.work(&*machine)
        });
        let hub = self.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (hub, machine) = (hub.clone(), machine.clone());
                thread::spawn(move || hub.client(stream, &*machine));
            }
        });
        Ok(socket)
    }

    pub fn publish(&self, event: &Event) {
        let encoded = encode(event);
        let state = &mut *self.state.lock().unwrap();
        match event {
            Event::Port(port) => {
                state.port = Some(*port);
                if *port != Port::Open {
                    // Another program may run after that.
                    state.status = None;
                }
            }
            Event::Packet { kind: packet::STATUS, .. } => state.status = Some(encoded.clone()),
            _ => {}
        }
        for client in state.clients.values().filter(|client| client.is_subscribed) {
            client.outbox.push(encoded.clone(), true);
        }
    }

    /// Whether the last client is gone, or one asked for the end. Nobody is let
    /// in any more.
    pub fn is_closing(&self) -> bool {
        self.state.lock().unwrap().is_closing
    }

    pub fn has_clients(&self) -> bool {
        !self.state.lock().unwrap().clients.is_empty()
    }

    /// Ends the connections once everybody has what was published before, or
    /// does not read it for a while.
    pub fn end(&self) {
        let mut state = self.state.lock().unwrap();
        state.is_closing = true;
        let outboxes: Vec<_> = state.clients.values().map(|client| client.outbox.clone()).collect();
        drop(state);
        for outbox in outboxes {
            outbox.close();
            let queue = outbox.queue.lock().unwrap();
            drop(outbox.changed.wait_timeout_while(queue, END_TIMEOUT, |queue| !queue.is_sent).unwrap());
        }
    }

    fn work(&self, machine: &dyn Machine) {
        loop {
            let state = self.state.lock().unwrap();
            let mut state = self.changed.wait_while(state, |s| s.jobs.is_empty()).unwrap();
            let job = state.jobs.pop_front();
            if let Some(Job::Command { client, .. }) = &job {
                state.running = Some(*client);
            }
            drop(state);
            match job {
                Some(Job::Command { client, id, call }) => {
                    let result = machine.execute(&call);
                    self.state.lock().unwrap().running = None;
                    self.answer(client, id, result);
                }
                Some(Job::EndScript) => machine.end_script(),
                None => {}
            }
        }
    }

    fn answer(&self, client: u64, id: u32, result: Result<Answer, String>) {
        let result = match result {
            Ok(answer) if answer.text.len() + answer.data.len() > MAX_ANSWER => Err("the answer is too long".into()),
            result => result,
        };
        if let Some(client) = self.state.lock().unwrap().clients.get(&client) {
            client.outbox.push(encode(&Event::Answer { id, result }), false);
        }
    }

    fn client(&self, mut stream: UnixStream, machine: &dyn Machine) {
        let Ok(mut writer) = stream.try_clone() else { return };
        let outbox = Arc::<Outbox>::default();
        let mut state = self.state.lock().unwrap();
        if state.is_closing {
            return;
        }
        let id = state.next_client;
        state.next_client += 1;
        outbox.push(encode(&Event::Hello(self.description.clone())), false);
        state.clients.insert(id, Client { outbox: outbox.clone(), is_subscribed: false });
        drop(state);
        thread::spawn({
            let outbox = outbox.clone();
            move || {
                while let Some(event) = outbox.pop() {
                    if writer.write_all(&event).is_err() {
                        break;
                    }
                }
                outbox.queue.lock().unwrap().is_sent = true;
                outbox.changed.notify_all();
                // Also ends the reader, whatever the client does.
                let _ = writer.shutdown(std::net::Shutdown::Both);
            }
        });

        while let Ok(request) = Request::read(&mut stream) {
            self.request(id, &outbox, request, machine);
        }

        outbox.close();
        let mut state = self.state.lock().unwrap();
        state.clients.remove(&id);
        state.waiting.retain(|waiting| waiting.client != id);
        state.jobs.retain(|job| !matches!(job, Job::Command { client, .. } if *client == id));
        if self.ends_with_clients && state.clients.is_empty() {
            state.is_closing = true;
            drop(state);
            machine.quit();
            state = self.state.lock().unwrap();
        }
        self.unlock(state, id, machine);
    }

    fn request(&self, client: u64, outbox: &Outbox, request: Request, machine: &dyn Machine) {
        let mut state = self.state.lock().unwrap();
        match request {
            Request::Subscribe { id } => {
                drop(state);
                let result = machine.open();
                state = self.state.lock().unwrap();
                if let Some(status) = &state.status {
                    outbox.push(status.clone(), false);
                }
                if let Some(port) = state.port {
                    outbox.push(encode(&Event::Port(port)), false);
                }
                outbox.push(encode(&Event::Answer { id, result: result.map(|()| Answer::default()) }), false);
                if let Some(client) = state.clients.get_mut(&client) {
                    client.is_subscribed = true;
                }
            }
            Request::Input(bytes) => {
                let result = busy(&state, client);
                drop(state);
                // Has no answer, so an error is one to no command.
                if let Err(error) = result.and_then(|()| machine.input(&bytes)) {
                    self.answer(client, 0, Err(error));
                }
            }
            Request::Command { id, call } => match busy(&state, client) {
                Ok(()) => {
                    // After those that the client gave before.
                    let is_own = |job: &Job| matches!(job, Job::Command { client: c, .. } if *c == client);
                    if !state.jobs.iter().any(is_own) && state.running.is_some_and(|running| running != client) {
                        drop(state);
                        if let Some(result) = machine.execute_meanwhile(&call) {
                            return self.answer(client, id, result);
                        }
                        state = self.state.lock().unwrap();
                    }
                    state.jobs.push_back(Job::Command { client, id, call });
                    self.changed.notify_all();
                }
                Err(error) => outbox.push(encode(&Event::Answer { id, result: Err(error) }), false),
            },
            Request::Lock { id, lock, wait } => {
                state.waiting.push_back(Waiting { client, id, lock });
                match &state.owner {
                    None => self.lock(state, machine),
                    Some(_) if wait => {}
                    Some(_) => {
                        state.waiting.pop_back();
                        let error = busy(&state, client).err().unwrap_or_else(|| "it is locked already".into());
                        outbox.push(encode(&Event::Answer { id, result: Err(error) }), false);
                    }
                }
            }
            Request::Unlock => self.unlock(state, client, machine),
            Request::Start => {
                drop(state);
                machine.start();
            }
            Request::Quit => {
                state.is_closing = true;
                drop(state);
                machine.quit();
            }
        }
    }

    /// Gives the lock to the first that waits for it.
    fn lock<'a>(&'a self, mut state: MutexGuard<'a, State>, machine: &dyn Machine) {
        while state.owner.is_none()
            && let Some(Waiting { client, id, lock }) = state.waiting.pop_front()
        {
            state.owner = Some((client, lock));
            drop(state);
            let result = match lock {
                Lock::Script => {
                    machine.begin_script();
                    Ok(())
                }
                Lock::Flash { close } => machine.begin_flash(close),
            };
            state = self.state.lock().unwrap();
            if result.is_err() {
                state.owner = None;
            }
            drop(state);
            self.answer(client, id, result.map(|()| Answer::default()));
            state = self.state.lock().unwrap();
            // It may have gone in the meantime, and found nothing to unlock.
            if !state.clients.contains_key(&client) && state.owner.is_some_and(|(owner, _)| owner == client) {
                self.release(&mut state, lock);
                drop(state);
                if matches!(lock, Lock::Flash { .. }) {
                    machine.end_flash();
                }
                state = self.state.lock().unwrap();
            }
        }
    }

    fn unlock<'a>(&'a self, mut state: MutexGuard<'a, State>, client: u64, machine: &dyn Machine) {
        let Some((_, lock)) = state.owner.filter(|(owner, _)| *owner == client) else { return };
        if matches!(lock, Lock::Flash { .. }) {
            drop(state);
            // With the lock, so that nobody uses the port before it is open.
            machine.end_flash();
            state = self.state.lock().unwrap();
        }
        self.release(&mut state, lock);
        self.lock(state, machine);
    }

    fn release(&self, state: &mut State, lock: Lock) {
        state.owner = None;
        if lock == Lock::Script {
            state.jobs.push_back(Job::EndScript);
            self.changed.notify_all();
        }
    }
}

/// An error if somebody else has a lock.
fn busy(state: &State, client: u64) -> Result<(), String> {
    match state.owner {
        Some((owner, lock)) if owner != client => Err(match lock {
            Lock::Script => "another process runs a script",
            Lock::Flash { .. } => "another process writes to the flash or resets the board",
        }
        .into()),
        _ => Ok(()),
    }
}

/// A socket that is removed when this is dropped, or with `remove`.
pub struct Socket {
    path: PathBuf,
    listener: UnixListener,
}

impl Socket {
    /// Takes the place of a socket that nobody listens to any more.
    pub fn listen(path: &Path) -> Result<Self, String> {
        let error = |e: std::io::Error| format!("{}: {e}", path.display());
        if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_socket()) {
            if UnixStream::connect(path).is_ok() {
                return Err(format!("{}: another process listens there", path.display()));
            }
            fs::remove_file(path).map_err(error)?;
        }
        Ok(Self { path: path.into(), listener: UnixListener::bind(path).map_err(error)? })
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;
    use crate::call::Value;
    use crate::client::Client as Remote;

    #[derive(Default)]
    struct Notes(Mutex<Vec<String>>);

    impl Notes {
        fn add(&self, note: impl Into<String>) {
            self.0.lock().unwrap().push(note.into());
        }

        fn wait_for(&self, note: &str) {
            for _ in 0..5000 {
                if self.0.lock().unwrap().iter().any(|n| n == note) {
                    return;
                }
                thread::sleep(Duration::from_millis(1));
            }
            panic!("no {note} in {:?}", self.0.lock().unwrap());
        }
    }

    impl Machine for Notes {
        fn open(&self) -> Result<(), String> {
            self.add("open");
            Ok(())
        }

        fn input(&self, bytes: &[u8]) -> Result<(), String> {
            self.add(format!("input {}", bytes.len()));
            Ok(())
        }

        fn execute(&self, call: &Call) -> Result<Answer, String> {
            self.add(call.to_string());
            match &call.name[..] {
                "bad" => Err("it is bad".into()),
                "hang" => {
                    self.wait_for("reset at once");
                    Err("it was reset".into())
                }
                "long" => Ok(Answer { text: String::new(), data: vec![1; MAX_ANSWER] }),
                "longer" => Ok(Answer { text: "x".into(), data: vec![1; MAX_ANSWER] }),
                _ => Ok(call.to_string().to_uppercase().into()),
            }
        }

        fn execute_meanwhile(&self, call: &Call) -> Option<Result<Answer, String>> {
            (call.name == "reset").then(|| {
                self.add("reset at once");
                Ok("AT ONCE".to_string().into())
            })
        }

        fn begin_script(&self) {
            self.add("begin script");
        }

        fn end_script(&self) {
            self.add("end script");
        }

        fn begin_flash(&self, close: bool) -> Result<(), String> {
            self.add(format!("begin flash {close}"));
            Ok(())
        }

        fn end_flash(&self) {
            self.add("end flash");
        }

        fn quit(&self) {
            self.add("quit");
        }
    }

    fn start(ends_with_clients: bool) -> (Arc<Hub>, Arc<Notes>, PathBuf, Socket) {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!("devkit-hub-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(name);
        let (hub, notes) = (Hub::new("a test", ends_with_clients), Arc::<Notes>::default());
        let socket = hub.serve(Socket::listen(&path).unwrap(), notes.clone()).unwrap();
        (hub, notes, path, socket)
    }

    fn call(name: &str) -> Call {
        Call::new(name, vec![])
    }

    const LOCKED: &str = "another process runs a script";
    const FLASHING: &str = "another process writes to the flash or resets the board";

    #[test]
    fn everybody_sees_the_same_and_commands_are_answered() {
        let (hub, notes, path, _socket) = start(false);
        let raw = |text: &str| Event::Raw(text.as_bytes().to_vec());
        let status = Event::Packet { kind: packet::STATUS, content: vec![1] };
        hub.publish(&status);
        hub.publish(&raw("before"));
        hub.publish(&Event::Port(Port::Open));
        let (mut a, mut b) = (Remote::connect(&path).unwrap(), Remote::connect(&path).unwrap());
        assert_eq!(a.description(), "a test");
        a.subscribe().unwrap();
        notes.wait_for("open");
        assert_eq!([a.next().unwrap(), a.next().unwrap()], [status, Event::Port(Port::Open)]);
        // What was there before is not that program any more.
        hub.publish(&Event::Port(Port::Flashing));
        b.subscribe().unwrap();
        assert_eq!([a.next().unwrap(), b.next().unwrap()], [const { Event::Port(Port::Flashing) }; 2]);
        hub.publish(&raw("after"));
        assert_eq!([a.next().unwrap(), b.next().unwrap()], [raw("after"), raw("after")]);
        assert_eq!(a.next_timeout(Duration::ZERO).unwrap(), None);
        hub.publish(&raw("kept"));
        let id = a.start_command(call("up")).unwrap();
        assert_eq!(a.answer_timeout(id, Duration::from_secs(5)).unwrap(), Some(Ok("UP".to_string().into())));
        assert_eq!(a.next_timeout(Duration::ZERO).unwrap(), Some(raw("kept")));
        assert_eq!(a.command(Call::new("tap", vec![Value::Unsigned(1)])), Ok("TAP 1".to_string().into()));
        assert_eq!(a.command(call("long")).map(|answer| answer.data.len()), Ok(MAX_ANSWER));
        assert_eq!(a.command(call("longer")), Err("the answer is too long".into()));
        assert_eq!(b.command(call("bad")), Err("it is bad".into()));
        a.send(&Request::Input(vec![1, 2])).unwrap();
        notes.wait_for("input 2");
        drop((a, b));
        assert!(!hub.is_closing());
    }

    #[test]
    fn some_commands_do_not_wait_for_those_of_others() {
        let (_hub, notes, path, _socket) = start(false);
        let [mut a, mut b] = [(); 2].map(|()| Remote::connect(&path).unwrap());
        assert_eq!(b.command(call("reset")), Ok("RESET".to_string().into()));
        let hang = a.start_command(call("hang")).unwrap();
        notes.wait_for("hang");
        // That of the same client waits for its turn, and so does what is no reset.
        let own = a.start_command(call("reset")).unwrap();
        let other = b.start_command(call("x")).unwrap();
        assert_eq!(b.answer_timeout(other, Duration::from_millis(20)).unwrap(), None);
        let mut c = Remote::connect(&path).unwrap();
        assert_eq!(c.command(call("reset")), Ok("AT ONCE".to_string().into()));
        let long = Duration::from_secs(5);
        assert_eq!(a.answer_timeout(hang, long).unwrap(), Some(Err("it was reset".into())));
        assert_eq!(a.answer_timeout(own, long).unwrap(), Some(Ok("RESET".to_string().into())));
        assert_eq!(b.answer_timeout(other, long).unwrap(), Some(Ok("X".to_string().into())));
    }

    #[test]
    fn locks_keep_the_others_from_sending() {
        let (hub, notes, path, _socket) = start(false);
        let [mut a, mut b, mut c] = [(); 3].map(|()| Remote::connect(&path).unwrap());
        a.lock(Lock::Script, false).unwrap();
        assert_eq!(b.command(call("x")), Err(LOCKED.into()));
        assert_eq!(b.lock(Lock::Flash { close: true }, false), Err(LOCKED.into()));
        assert_eq!(a.command(call("x")), Ok("X".to_string().into()));
        // The next one gets it as soon as it is free, also if its owner is gone.
        let id = b.start_lock(Lock::Flash { close: true }, true).unwrap();
        assert_eq!(b.answer_timeout(id, Duration::from_millis(1)).unwrap(), None);
        drop(a);
        assert_eq!(b.next().unwrap(), Event::Answer { id, result: Ok(Answer::default()) });
        notes.wait_for("begin flash true");
        assert_eq!(c.command(call("x")), Err(FLASHING.into()));
        assert_eq!(c.lock(Lock::Script, false), Err(FLASHING.into()));
        c.send(&Request::Input(vec![1])).unwrap();
        assert_eq!(c.next().unwrap(), Event::Answer { id: 0, result: Err(FLASHING.into()) });
        b.send(&Request::Unlock).unwrap();
        c.lock(Lock::Script, true).unwrap();
        drop(c);
        notes.wait_for("end flash");
        notes.wait_for("end script");
        assert!(!hub.is_closing());
    }

    #[test]
    fn it_ends_with_its_last_client() {
        let (hub, notes, path, socket) = start(true);
        let (a, b) = (Remote::connect(&path).unwrap(), Remote::connect(&path).unwrap());
        drop(a);
        thread::sleep(Duration::from_millis(20));
        assert!(!hub.is_closing());
        drop(b);
        notes.wait_for("quit");
        assert!(hub.is_closing() && Remote::connect(&path).is_err());
        drop(socket);
        assert!(!path.exists());
    }

    #[test]
    fn one_that_does_not_read_only_loses_its_own() {
        let (hub, _, path, _socket) = start(false);
        let mut slow = Remote::connect(&path).unwrap();
        slow.subscribe().unwrap();
        let big = Event::Raw(vec![b'x'; 1 << 19]);
        for _ in 0..100 {
            hub.publish(&big);
        }
        let mut seen = 0;
        while slow.next().unwrap() == big {
            seen += 1;
            if seen == 30 {
                hub.publish(&big);
            }
        }
        assert!((30..100).contains(&seen), "{seen}");
    }
}
