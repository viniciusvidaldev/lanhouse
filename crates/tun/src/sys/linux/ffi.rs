use std::ffi::{c_int, c_short, c_ulong, c_ushort};

pub const IFNAMSIZ: usize = 16;

pub const TUNSETIFF: c_ulong = 0x400454ca;
pub const IFF_TUN: c_short = 0x0001;
pub const IFF_NO_PI: c_short = 0x1000;
pub const IFF_UP: c_short = 0x0001;

pub const SIOCGIFFLAGS: c_ulong = 0x8913;
pub const SIOCSIFFLAGS: c_ulong = 0x8914;
pub const SIOCSIFADDR: c_ulong = 0x8916;
pub const SIOCSIFNETMASK: c_ulong = 0x891c;
pub const SIOCSIFMTU: c_ulong = 0x8922;

// for setting up the netdevice
pub const AF_INET: c_ushort = 2;
pub const SOCK_DGRAM: c_int = 2;
pub const SOCK_CLOEXEC: c_int = 0o2000000;

unsafe extern "C" {
    pub fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    pub fn socket(domain: c_int, ty: c_int, protocol: c_int) -> c_int;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SockAddrIn {
    pub family: c_ushort,
    pub port: u16,
    pub addr: [u8; 4],
    pub pad: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union IfReqData {
    pub flags: c_short,
    pub mtu: c_int,
    pub addr: SockAddrIn,
    // union size must be 24 bytes
    raw: [u8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfReq {
    pub name: [u8; IFNAMSIZ],
    pub data: IfReqData,
}

impl IfReq {
    pub fn zeroed() -> Self {
        Self {
            name: [0; _],
            data: IfReqData { raw: [0; _] },
        }
    }
}

const _: () = assert!(std::mem::size_of::<IfReqData>() == 24);
const _: () = assert!(std::mem::size_of::<IfReq>() == 40);
