use std::{io, net::Ipv4Addr};

use tun::{Config, Tun};

fn main() -> io::Result<()> {
    let config = Config {
        name: None,
        addr: Ipv4Addr::new(10, 7, 0, 1),
        prefix_len: 24,
        mtu: tun::DEFAULT_MTU,
    };

    let tun = Tun::create(&config)?;
    println!("{} up, mtu {}", tun.name(), tun.mtu());

    let mut buf = vec![0u8; tun.mtu() as usize];
    loop {
        let n = tun.recv(&mut buf)?;
        print_packet(&buf[..n]);
    }
}

fn print_packet(p: &[u8]) {
    if p.len() < 20 || p[0] >> 4 != 4 {
        println!("non ipv4 packet, {} bytes", p.len());
        return;
    }

    let src = Ipv4Addr::new(p[12], p[13], p[14], p[15]);
    let dst = Ipv4Addr::new(p[16], p[17], p[18], p[19]);
    println!("{src} > {dst} proto {} len {}", p[9], p.len());
}
