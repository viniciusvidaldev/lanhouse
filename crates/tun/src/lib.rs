mod sys;

use std::{io, net::Ipv4Addr};

const DEFAULT_MTU: u16 = 1500;

pub struct Config {
    /// `None` lets the kernel pick `lanhouse%d`. Max 15 bytes.
    name: Option<String>,
    /// This node's address on the virtual network.
    addr: Ipv4Addr,
    /// Sets the netmask and the route that sends the subnet into the tun.
    prefix_len: u8,
    /// Must leave room for the outer UDP encapsulation. `None` keeps 1500.
    mtu: u16,
}

impl Config {
    pub fn new(addr: Ipv4Addr, prefix_len: u8) -> Self {
        Self {
            name: None,
            addr,
            prefix_len,
            mtu: DEFAULT_MTU,
        }
    }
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
}
