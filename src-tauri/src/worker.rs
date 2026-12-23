//! One thread owns Path of Building. It is started when needed and dropped after 5 idle minutes.
use engine::{Character, Comparison, Session, Swap, Upgrades};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;

pub enum Job {
    Read(String, Vec<Swap>, Sender<Result<Character, String>>),
    Compare(String, Vec<Swap>, String, Sender<Result<Comparison, String>>),
    Upgrades(String, Vec<Swap>, Vec<String>, Sender<Result<Upgrades, String>>),
}

pub struct Worker(pub Sender<Job>);

impl Worker {
    pub fn start() -> Self {
        let (tx, rx) = channel::<Job>();
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024) // Path of Building needs a deep stack
            .spawn(move || {
                let mut session: Option<Session> = None;
                loop {
                    let job = match rx.recv_timeout(Duration::from_secs(300)) {
                        Ok(job) => job,
                        Err(RecvTimeoutError::Timeout) => {
                            session = None;
                            continue;
                        }
                        Err(RecvTimeoutError::Disconnected) => break,
                    };
                    match job {
                        Job::Upgrades(code, swaps, skills, reply) => {
                            let r = ready(&mut session).and_then(|s| s.upgrades(&code, &swaps, &skills));
                            if r.is_err() {
                                session = None;
                            }
                            let _ = reply.send(r);
                        }
                        Job::Read(code, swaps, reply) => {
                            let r = ready(&mut session).and_then(|s| s.character(&code, &swaps));
                            if r.is_err() {
                                session = None; // start clean after a failure
                            }
                            let _ = reply.send(r);
                        }
                        Job::Compare(code, swaps, item, reply) => {
                            let r = ready(&mut session).and_then(|s| s.compare(&code, &swaps, &item));
                            if r.is_err() {
                                session = None;
                            }
                            let _ = reply.send(r);
                        }
                    }
                }
            })
            .expect("worker thread");
        Self(tx)
    }
}

fn ready(session: &mut Option<Session>) -> Result<&Session, String> {
    if session.is_none() {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let pob = exe.parent().ok_or("No app folder")?.join("pob");
        *session = Some(Session::start(&pob)?);
    }
    session.as_ref().ok_or_else(|| "Path of Building did not start".to_string())
}
