mod linux;

#[cfg(target_os = "linux")]
pub use linux::{Handle, create};

#[cfg(not(any(target_os = "linux")))]
compile_error!("unsupported platform");

pub struct Created {
    pub handle: Handle,
    pub name: String,
}
