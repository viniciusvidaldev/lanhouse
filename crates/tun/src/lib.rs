mod sys;

use std::{io, net::Ipv4Addr};

pub const DEFAULT_MTU: u16 = 1500;

pub struct Config {
    /// `None` lets the kernel pick `lanhouse%d`. Max 15 bytes.
    pub name: Option<String>,
    /// This node's address on the virtual network.
    pub addr: Ipv4Addr,
    /// Sets the netmask and the route that sends the subnet into the tun.
    pub prefix_len: u8,
    /// Must leave room for the outer UDP encapsulation. `None` keeps 1500.
    pub mtu: u16,
}

pub struct Tun {
    handle: sys::Handle,
    name: String,
    mtu: u16,
}

impl Tun {
    pub fn create(cfg: &Config) -> io::Result<Self> {
        let c = sys::create(cfg)?;
        Ok(Self {
            handle: c.handle,
            name: c.name,
            mtu: cfg.mtu,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn mtu(&self) -> u16 {
        self.mtu
    }

    pub fn recv(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.handle.recv(buf)
    }

    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        self.handle.send(buf)
    }
}
