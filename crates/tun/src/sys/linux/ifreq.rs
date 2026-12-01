use std::{
    ffi::{CStr, c_int, c_short, c_ulong},
    io,
    net::Ipv4Addr,
    os::fd::{AsFd, AsRawFd},
};

use crate::sys::linux::{cvt, ffi};

#[derive(Clone, Copy)]
pub struct IfReq(ffi::IfReq);

impl IfReq {
    pub fn new(name: &str) -> io::Result<Self> {
        let bytes = name.as_bytes();
        if bytes.len() >= ffi::IFNAMSIZ {
            let msg = format!(
                "interface name too long: {} bytes, max {}",
                bytes.len(),
                ffi::IFNAMSIZ - 1
            );
            return Err(io::Error::new(io::ErrorKind::InvalidInput, msg));
        }

        let mut raw = ffi::IfReq::zeroed();
        raw.name[..bytes.len()].copy_from_slice(bytes);
        Ok(Self(raw))
    }

    pub fn name(&self) -> io::Result<&str> {
        let Ok(cstr) = CStr::from_bytes_until_nul(&self.0.name) else {
            let err = io::Error::new(io::ErrorKind::InvalidData, "bad interface name");
            return Err(err);
        };
        cstr.to_str()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub fn flags(&self) -> c_short {
        unsafe { self.0.data.flags }
    }

    pub fn set_flags(&mut self, flags: c_short) {
        self.0.data.flags = flags;
    }

    pub fn set_mtu(&mut self, mtu: c_int) {
        self.0.data.mtu = mtu;
    }

    pub fn set_addr(&mut self, addr: Ipv4Addr) {
        self.0.data.addr = ffi::SockAddrIn {
            family: ffi::AF_INET,
            port: 0,
            addr: addr.octets(),
            pad: [0; 8],
        };
    }

    /// `request` must be an ioctl whose argument is a `struct ifreq`.
    pub fn ioctl(&mut self, fd: impl AsFd, request: c_ulong) -> io::Result<()> {
        let rc = unsafe { ffi::ioctl(fd.as_fd().as_raw_fd(), request, &mut self.0) };
        cvt(rc)?;
        Ok(())
    }
}
