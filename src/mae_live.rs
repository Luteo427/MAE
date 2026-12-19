//! Local editor connection. Each request is an independent MAE control packet.
use crate::{AudioSystem, Result};
use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, UdpSocket};
#[derive(Serialize, Deserialize)]
pub enum LiveCommand {
    Probe,
    Play(String),
    StopAll,
    Global(String, f32),
    Bus {
        name: String,
        gain: f32,
        cutoff: f32,
        delay: f32,
        mute: bool,
    },
    Snapshot(usize),
    FadeSnapshot(usize, f32),
}
#[derive(Debug, Serialize, Deserialize)]
pub struct LiveReply {
    pub voices: usize,
    pub peak: f32,
    pub error: Option<String>,
}
pub const LIVE_PORT: u16 = 37103;
pub struct LiveServer(UdpSocket);
impl LiveServer {
    pub fn open(port: u16) -> Result<Self> {
        let sock = UdpSocket::bind((Ipv4Addr::LOCALHOST, port))?;
        sock.set_nonblocking(true)?;
        Ok(Self(sock))
    }
    pub fn port(&self) -> Result<u16> {
        Ok(self.0.local_addr()?.port())
    }
    pub fn update(&self, audio: &mut AudioSystem) -> Result<()> {
        audio.update();
        let mut buf = [0; 8192];
        for _ in 0..32 {
            let (n, peer) = match self.0.recv_from(&mut buf) {
                Ok(v) => v,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e.into()),
            };
            let result = (|| -> Result<()> {
                let cmd: LiveCommand = ron::de::from_bytes(&buf[..n])?;
                match cmd {
                    LiveCommand::Probe => Ok(()),
                    LiveCommand::Play(path) => audio.play(&path, 0., [0.; 3]).map(|_| ()),
                    LiveCommand::StopAll => {
                        audio.stop_all();
                        Ok(())
                    }
                    LiveCommand::Global(n, v) => audio.set_global(&n, v),
                    LiveCommand::Bus {
                        name,
                        gain,
                        cutoff,
                        delay,
                        mute,
                    } => audio.set_bus(&name, gain, cutoff, delay, mute),
                    LiveCommand::Snapshot(i) => audio.recall_snapshot(i),
                    LiveCommand::FadeSnapshot(i, t) => audio.recall_snapshot_over(i, t),
                }
            })();
            let (voices, peak) = audio.stats();
            let reply = LiveReply {
                voices,
                peak,
                error: result.err().map(|e| e.to_string()),
            };
            self.0.send_to(ron::to_string(&reply)?.as_bytes(), peer)?;
        }
        Ok(())
    }
}
pub struct LiveClient(UdpSocket);
impl LiveClient {
    pub fn connect(port: u16) -> Result<Self> {
        let s = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        s.connect((Ipv4Addr::LOCALHOST, port))?;
        s.set_nonblocking(true)?;
        Ok(Self(s))
    }
    pub fn send(&self, c: &LiveCommand) -> Result<()> {
        self.0.send(ron::to_string(c)?.as_bytes())?;
        Ok(())
    }
    pub fn poll(&self) -> Result<Option<LiveReply>> {
        let mut b = [0; 8192];
        match self.0.recv(&mut b) {
            Ok(n) => Ok(Some(ron::de::from_bytes(&b[..n])?)),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}
