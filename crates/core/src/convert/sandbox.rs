//! Landlock for LibreOffice workers. A worker may read the system and the
//! fonts, read and write its own directory, and create sockets in `/tmp`,
//! where LibreOffice puts its pipes. It can't read or list anything else
//! under `/tmp`, so not other workers' files or the service's request files,
//! and it can't read `/proc`. Where the kernel has Landlock ABI 6, it also
//! can't signal or reach the abstract sockets of processes outside it.
//!
//! The ruleset is built before the fork, and the child only calls
//! `prctl` and `landlock_restrict_self`, which are async-signal-safe.

use std::path::Path;

/// What the running kernel gives a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Landlock confines each worker; the ABI version it uses.
    On(u32),
    /// The kernel has no Landlock, or a seccomp profile blocks it.
    Unavailable,
    /// `RUSTICDOC_LIBREOFFICE_SANDBOX_DISABLED` turned it off.
    Disabled,
}

/// A ruleset ready to enter in a worker's child process.
pub(super) struct Sandbox {
    #[cfg(target_os = "linux")]
    fd: Option<std::os::fd::OwnedFd>,
}

/// Directories a worker may read and run from. Missing ones are skipped.
#[cfg(target_os = "linux")]
const SYSTEM: &[&str] = &[
    "/usr",
    "/etc",
    "/bin",
    "/sbin",
    "/lib",
    "/lib64",
    "/opt",
    "/sys",
    "/var/cache/fontconfig",
];

/// Devices a worker may read and write.
#[cfg(target_os = "linux")]
const DEVICES: &[&str] = &["/dev/null", "/dev/zero", "/dev/random", "/dev/urandom"];

/// Where LibreOffice creates its pipes: `/tmp`, or `/var/tmp` when `/tmp` isn't
/// writable. Paths that don't depend on `TMPDIR`.
#[cfg(target_os = "linux")]
const PIPE_DIRS: &[&str] = &["/tmp", "/var/tmp"];

impl Sandbox {
    /// A ruleset for a worker whose own directory is `dir` and that reads
    /// `readable` too. `None` inside when Landlock is off or unavailable.
    #[cfg(target_os = "linux")]
    pub fn new(enabled: bool, dir: &Path, readable: &[&Path]) -> std::io::Result<Self> {
        if !enabled {
            return Ok(Self { fd: None });
        }
        let Status::On(abi) = kernel_status() else {
            return Ok(Self { fd: None });
        };
        imp::build(abi, dir, readable).map(|fd| Self { fd: Some(fd) })
    }

    #[cfg(not(target_os = "linux"))]
    pub fn new(_enabled: bool, _dir: &Path, _readable: &[&Path]) -> std::io::Result<Self> {
        Ok(Self {})
    }

    /// The descriptor to pass to [`enter`] in the child.
    #[cfg(target_os = "linux")]
    pub fn raw_fd(&self) -> Option<std::os::fd::RawFd> {
        use std::os::fd::AsRawFd;
        self.fd.as_ref().map(|fd| fd.as_raw_fd())
    }
}

/// What a worker started now would get.
pub fn status(enabled: bool) -> Status {
    if enabled {
        kernel_status()
    } else {
        Status::Disabled
    }
}

#[cfg(target_os = "linux")]
fn kernel_status() -> Status {
    static ABI: std::sync::OnceLock<Status> = std::sync::OnceLock::new();
    *ABI.get_or_init(|| match imp::abi() {
        Some(abi) => Status::On(abi),
        None => Status::Unavailable,
    })
}

#[cfg(not(target_os = "linux"))]
fn kernel_status() -> Status {
    Status::Unavailable
}

/// Confines the calling process with the ruleset `fd`. For a child between
/// fork and exec: it makes two system calls and allocates nothing.
///
/// # Safety
/// `fd` must be a Landlock ruleset descriptor that stays open for the call.
#[cfg(target_os = "linux")]
pub(super) unsafe fn enter(fd: std::os::fd::RawFd) -> std::io::Result<()> {
    // SAFETY: plain system calls on integers.
    unsafe {
        if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        if libc::syscall(libc::SYS_landlock_restrict_self, fd, 0u32) != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
mod imp {
    use std::ffi::CString;
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    use super::{DEVICES, PIPE_DIRS, SYSTEM};

    const CREATE_RULESET_VERSION: u32 = 1;
    const RULE_PATH_BENEATH: u32 = 1;

    const EXECUTE: u64 = 1 << 0;
    const WRITE_FILE: u64 = 1 << 1;
    const READ_FILE: u64 = 1 << 2;
    const READ_DIR: u64 = 1 << 3;
    const MAKE_SOCK: u64 = 1 << 9;
    const TRUNCATE: u64 = 1 << 14;
    const IOCTL_DEV: u64 = 1 << 15;

    const SCOPE_ABSTRACT_UNIX_SOCKET: u64 = 1 << 0;
    const SCOPE_SIGNAL: u64 = 1 << 1;

    #[repr(C)]
    struct RulesetAttr {
        handled_access_fs: u64,
        handled_access_net: u64,
        scoped: u64,
    }

    #[repr(C, packed)]
    struct PathBeneathAttr {
        allowed_access: u64,
        parent_fd: i32,
    }

    /// The Landlock ABI the kernel offers, or `None`.
    pub(super) fn abi() -> Option<u32> {
        // SAFETY: a null attribute with the version flag only returns a number.
        let v = unsafe {
            libc::syscall(
                libc::SYS_landlock_create_ruleset,
                std::ptr::null::<RulesetAttr>(),
                0usize,
                CREATE_RULESET_VERSION,
            )
        };
        (v > 0).then_some(v as u32)
    }

    /// Every filesystem right the ABI knows.
    fn handled_fs(abi: u32) -> u64 {
        let mut all = (1 << 13) - 1;
        if abi >= 2 {
            all |= 1 << 13; // REFER
        }
        if abi >= 3 {
            all |= TRUNCATE;
        }
        if abi >= 5 {
            all |= IOCTL_DEV;
        }
        all
    }

    pub(super) fn build(abi: u32, dir: &Path, readable: &[&Path]) -> std::io::Result<OwnedFd> {
        let handled = handled_fs(abi);
        // The struct grew `scoped` in ABI 6; older kernels want the short size.
        let (scoped, size) = if abi >= 6 {
            (
                SCOPE_ABSTRACT_UNIX_SOCKET | SCOPE_SIGNAL,
                size_of::<RulesetAttr>(),
            )
        } else {
            (0, 2 * size_of::<u64>())
        };
        let attr = RulesetAttr {
            handled_access_fs: handled,
            handled_access_net: 0,
            scoped,
        };
        // SAFETY: `attr` outlives the call and `size` doesn't exceed it.
        let fd = unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, &attr, size, 0u32) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: the kernel just returned this descriptor, and nothing else owns it.
        let ruleset = unsafe { OwnedFd::from_raw_fd(fd as i32) };
        let read = EXECUTE | READ_FILE | READ_DIR;
        for path in SYSTEM {
            allow(&ruleset, Path::new(path), read & handled, false)?;
        }
        for path in readable {
            allow(&ruleset, path, read & handled, false)?;
        }
        for path in DEVICES {
            allow(
                &ruleset,
                Path::new(path),
                (READ_FILE | WRITE_FILE) & handled,
                false,
            )?;
        }
        for path in PIPE_DIRS {
            allow(&ruleset, Path::new(path), MAKE_SOCK, false)?;
        }
        allow(&ruleset, dir, handled, true)?;
        Ok(ruleset)
    }

    /// Adds a rule for `path`. A missing path is skipped unless `required`.
    /// On a file, only the rights that apply to files are kept.
    fn allow(
        ruleset: &OwnedFd,
        path: &Path,
        mut access: u64,
        required: bool,
    ) -> std::io::Result<()> {
        use std::os::fd::AsRawFd;
        let c = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| std::io::Error::other("a path with a NUL byte"))?;
        // SAFETY: `c` is a valid C string for the call.
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if fd < 0 {
            let e = std::io::Error::last_os_error();
            return if required || e.kind() != std::io::ErrorKind::NotFound {
                Err(e)
            } else {
                Ok(())
            };
        }
        // SAFETY: just opened, owned here.
        let parent = unsafe { OwnedFd::from_raw_fd(fd) };
        if !path.is_dir() {
            access &= EXECUTE | WRITE_FILE | READ_FILE | TRUNCATE | IOCTL_DEV;
        }
        if access == 0 {
            return Ok(());
        }
        let rule = PathBeneathAttr {
            allowed_access: access,
            parent_fd: parent.as_raw_fd(),
        };
        // SAFETY: `rule` outlives the call; both descriptors are open.
        let r = unsafe {
            libc::syscall(
                libc::SYS_landlock_add_rule,
                ruleset.as_raw_fd(),
                RULE_PATH_BENEATH,
                &rule,
                0u32,
            )
        };
        if r != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}
