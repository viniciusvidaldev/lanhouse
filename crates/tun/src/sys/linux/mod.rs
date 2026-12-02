mod ffi;
mod ifreq;

use std::{
    ffi::c_int,
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    net::Ipv4Addr,
    os::fd::{FromRawFd, OwnedFd},
};

use crate::{
    Config,
    sys::{Created, linux::ifreq::IfReq},
};

const DEFAULT_NAME: &str = "lanhouse%d";

pub fn create(config: &Config) -> io::Result<Created> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/net/tun")?;

    let mut req = IfReq::new(config.name.as_deref().unwrap_or(DEFAULT_NAME))?;
    req.set_flags(ffi::IFF_TUN | ffi::IFF_NO_PI);
    req.ioctl(&file, ffi::TUNSETIFF)?;
    let name = req.name()?.to_owned();

    let iface = Interface::open(&name)?;
    iface.set_addr(config.addr, netmask(config.prefix_len)?)?;
    iface.set_mtu(c_int::from(config.mtu))?;
    iface.up()?;

    let c = Created {
        handle: Handle { file },
        name,
    };

    Ok(c)
}

fn netmask(prefix_len: u8) -> io::Result<Ipv4Addr> {
    if prefix_len > 32 {
        let msg = format!("prefix length {prefix_len} out of range, max 32");
        return Err(io::Error::new(io::ErrorKind::InvalidInput, msg));
    }

    // Leading prefix_len bits set, rest zero. /24 becomes 255.255.255.0.
    let bits = u32::MAX
        .checked_shl(32 - u32::from(prefix_len))
        .unwrap_or(0);
    Ok(Ipv4Addr::from(bits))
}

struct Interface {
    sock: OwnedFd,
    template: IfReq,
}

impl Interface {
    fn open(name: &str) -> io::Result<Self> {
        let fd = cvt(unsafe {
            // this socket is used as a handle to configure the netdevice
            ffi::socket(
                ffi::AF_INET as c_int,
                ffi::SOCK_DGRAM | ffi::SOCK_CLOEXEC,
                0,
            )
        })?;

        let i = Self {
            sock: unsafe { OwnedFd::from_raw_fd(fd) },
            template: IfReq::new(name)?,
        };

        Ok(i)
    }

    fn set_addr(&self, addr: Ipv4Addr, mask: Ipv4Addr) -> io::Result<()> {
        let mut req = self.template;
        // SIOCSIFADDR resets the netmask to a classful default, so the mask goes second.
        req.set_addr(addr);
        req.ioctl(&self.sock, ffi::SIOCSIFADDR)?;
        req.set_addr(mask);
        req.ioctl(&self.sock, ffi::SIOCSIFNETMASK)?;
        Ok(())
    }

    fn set_mtu(&self, mtu: c_int) -> io::Result<()> {
        let mut req = self.template;
        req.set_mtu(mtu);
        req.ioctl(&self.sock, ffi::SIOCSIFMTU)
    }

    /// Brings the interface up, like `ip link set <name> up`.
    fn up(&self) -> io::Result<()> {
        let mut req = self.template;
        // Get the device's flags from the kernel, add IFF_UP, and send them all back,
        // since there is no ioctl to set a single flag.
        req.ioctl(&self.sock, ffi::SIOCGIFFLAGS)?;
        req.set_flags(req.flags() | ffi::IFF_UP);
        req.ioctl(&self.sock, ffi::SIOCSIFFLAGS)
    }
}

fn cvt(rc: c_int) -> io::Result<c_int> {
    if rc == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(rc)
}

pub struct Handle {
    file: File,
}

impl Handle {
    pub fn recv(&self, buf: &mut [u8]) -> io::Result<usize> {
        (&self.file).read(buf)
    }

    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        (&self.file).write(buf)
    }
}
