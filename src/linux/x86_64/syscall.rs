#[inline(always)]
const fn check_err(ret: usize) -> Result<usize, i32> {
    let ret_isize = ret as isize;
    if ret_isize > -4096 && ret_isize < 0 {
        Err(-(ret_isize as i32))
    } else {
        Ok(ret)
    }
}

macro_rules! sys {
    ($n:expr) => {{
        let ret: usize;
        unsafe {
            core::arch::asm!(
                "syscall",
                in("rax") $n,
                out("rcx") _, out("r11") _,
                lateout("rax") ret,
                options(nostack)
            );
        }
        check_err(ret)
    }};

    ($n:expr, $a1:expr) => {{
        let ret: usize;
        unsafe {
            core::arch::asm!(
                "syscall",
                in("rax") $n,
                in("rdi") $a1,
                out("rcx") _, out("r11") _,
                lateout("rax") ret,
                options(nostack)
            );
        }
        check_err(ret)
    }};

    ($n:expr, $a1:expr, $a2:expr) => {{
        let ret: usize;
        unsafe {
            core::arch::asm!(
                "syscall",
                in("rax") $n,
                in("rdi") $a1,
                in("rsi") $a2,
                out("rcx") _, out("r11") _,
                lateout("rax") ret,
                options(nostack)
            );
        }
        check_err(ret)
    }};

    ($n:expr, $a1:expr, $a2:expr, $a3:expr) => {{
        let ret: usize;
        unsafe {
            core::arch::asm!(
                "syscall",
                in("rax") $n,
                in("rdi") $a1,
                in("rsi") $a2,
                in("rdx") $a3,
                out("rcx") _, out("r11") _,
                lateout("rax") ret,
                options(nostack)
            );
        }
        check_err(ret)
    }};

    ($n:expr, $a1:expr, $a2:expr, $a3:expr, $a4:expr) => {{
        let ret: usize;
        unsafe {
            core::arch::asm!(
                "syscall",
                in("rax") $n,
                in("rdi") $a1,
                in("rsi") $a2,
                in("rdx") $a3,
                in("r10") $a4,
                out("rcx") _, out("r11") _,
                lateout("rax") ret,
                options(nostack)
            );
        }
        check_err(ret)
    }};

    ($n:expr, $a1:expr, $a2:expr, $a3:expr, $a4:expr, $a5:expr) => {{
        let ret: usize;
        unsafe {
            core::arch::asm!(
                "syscall",
                in("rax") $n,
                in("rdi") $a1,
                in("rsi") $a2,
                in("rdx") $a3,
                in("r10") $a4,
                in("r8")  $a5,
                out("rcx") _, out("r11") _,
                lateout("rax") ret,
                options(nostack)
            );
        }
        check_err(ret)
    }};

    ($n:expr, $a1:expr, $a2:expr, $a3:expr, $a4:expr, $a5:expr, $a6:expr) => {{
        let ret: usize;
        unsafe {
            core::arch::asm!(
                "syscall",
                in("rax") $n,
                in("rdi") $a1,
                in("rsi") $a2,
                in("rdx") $a3,
                in("r10") $a4,
                in("r8")  $a5,
                in("r9")  $a6,
                out("rcx") _, out("r11") _,
                lateout("rax") ret,
                options(nostack)
            );
        }
        check_err(ret)
    }};
}

#[inline(always)]
pub fn read(fd: i32, buf: *mut u8, count: usize) -> Result<usize, i32> {
    sys!(0, fd as usize, buf as usize, count)
}
#[inline(always)]
pub fn write(fd: i32, buf: *const u8, count: usize) -> Result<usize, i32> {
    sys!(1, fd as usize, buf as usize, count)
}
#[inline(always)]
pub fn open(filename: *const u8, flags: i32, mode: u32) -> Result<usize, i32> {
    sys!(2, filename as usize, flags as usize, mode as usize)
}
#[inline(always)]
pub fn close(fd: i32) -> Result<usize, i32> {
    sys!(3, fd as usize)
}
#[inline(always)]
pub fn stat(filename: *const u8, statbuf: *mut u8) -> Result<usize, i32> {
    sys!(4, filename as usize, statbuf as usize)
}
#[inline(always)]
pub fn fstat(fd: i32, statbuf: *mut u8) -> Result<usize, i32> {
    sys!(5, fd as usize, statbuf as usize)
}
#[inline(always)]
pub fn lstat(filename: *const u8, statbuf: *mut u8) -> Result<usize, i32> {
    sys!(6, filename as usize, statbuf as usize)
}
#[inline(always)]
pub fn poll(fds: *mut u8, nfds: u32, timeout: i32) -> Result<usize, i32> {
    sys!(7, fds as usize, nfds as usize, timeout as usize)
}
#[inline(always)]
pub fn lseek(fd: i32, offset: isize, whence: i32) -> Result<usize, i32> {
    sys!(8, fd as usize, offset as usize, whence as usize)
}
#[inline(always)]
pub fn mmap(
    addr: *mut u8,
    len: usize,
    prot: i32,
    flags: i32,
    fd: i32,
    off: usize,
) -> Result<usize, i32> {
    sys!(
        9,
        addr as usize,
        len,
        prot as usize,
        flags as usize,
        fd as usize,
        off
    )
}
#[inline(always)]
pub fn mprotect(addr: *mut u8, len: usize, prot: i32) -> Result<usize, i32> {
    sys!(10, addr as usize, len, prot as usize)
}
#[inline(always)]
pub fn munmap(addr: *mut u8, len: usize) -> Result<usize, i32> {
    sys!(11, addr as usize, len)
}
#[inline(always)]
pub fn brk(addr: usize) -> Result<usize, i32> {
    sys!(12, addr)
}
#[inline(always)]
pub fn rt_sigaction(
    sig: i32,
    act: *const u8,
    oact: *mut u8,
    sigsetsize: usize,
) -> Result<usize, i32> {
    sys!(13, sig as usize, act as usize, oact as usize, sigsetsize)
}
#[inline(always)]
pub fn rt_sigprocmask(
    how: i32,
    set: *const u8,
    oldset: *mut u8,
    sigsetsize: usize,
) -> Result<usize, i32> {
    sys!(14, how as usize, set as usize, oldset as usize, sigsetsize)
}
#[inline(always)]
pub fn rt_sigreturn() -> Result<usize, i32> {
    sys!(15)
}
#[inline(always)]
pub fn ioctl(fd: i32, request: u32, arg: usize) -> Result<usize, i32> {
    sys!(16, fd as usize, request as usize, arg)
}
#[inline(always)]
pub fn pread64(fd: i32, buf: *mut u8, count: usize, offset: usize) -> Result<usize, i32> {
    sys!(17, fd as usize, buf as usize, count, offset)
}
#[inline(always)]
pub fn pwrite64(fd: i32, buf: *const u8, count: usize, offset: usize) -> Result<usize, i32> {
    sys!(18, fd as usize, buf as usize, count, offset)
}
#[inline(always)]
pub fn readv(fd: i32, iov: *const u8, iovcnt: i32) -> Result<usize, i32> {
    sys!(19, fd as usize, iov as usize, iovcnt as usize)
}
#[inline(always)]
pub fn writev(fd: i32, iov: *const u8, iovcnt: i32) -> Result<usize, i32> {
    sys!(20, fd as usize, iov as usize, iovcnt as usize)
}
#[inline(always)]
pub fn access(filename: *const u8, mode: i32) -> Result<usize, i32> {
    sys!(21, filename as usize, mode as usize)
}
#[inline(always)]
pub fn pipe(pipefd: *mut i32) -> Result<usize, i32> {
    sys!(22, pipefd as usize)
}
#[inline(always)]
pub fn select(
    n: i32,
    inp: *mut u8,
    outp: *mut u8,
    exp: *mut u8,
    tvp: *mut u8,
) -> Result<usize, i32> {
    sys!(
        23,
        n as usize,
        inp as usize,
        outp as usize,
        exp as usize,
        tvp as usize
    )
}
#[inline(always)]
pub fn sched_yield() -> Result<usize, i32> {
    sys!(24)
}
#[inline(always)]
pub fn mremap(
    old_address: *mut u8,
    old_size: usize,
    new_size: usize,
    flags: i32,
    new_address: *mut u8,
) -> Result<usize, i32> {
    sys!(
        25,
        old_address as usize,
        old_size,
        new_size,
        flags as usize,
        new_address as usize
    )
}
#[inline(always)]
pub fn msync(addr: *mut u8, len: usize, flags: i32) -> Result<usize, i32> {
    sys!(26, addr as usize, len, flags as usize)
}
#[inline(always)]
pub fn mincore(addr: *mut u8, len: usize, vec: *mut u8) -> Result<usize, i32> {
    sys!(27, addr as usize, len, vec as usize)
}
#[inline(always)]
pub fn madvise(addr: *mut u8, len: usize, advice: i32) -> Result<usize, i32> {
    sys!(28, addr as usize, len, advice as usize)
}
#[inline(always)]
pub fn shmget(key: i32, size: usize, shmflg: i32) -> Result<usize, i32> {
    sys!(29, key as usize, size, shmflg as usize)
}
#[inline(always)]
pub fn shmat(shmid: i32, shmaddr: *const u8, shmflg: i32) -> Result<usize, i32> {
    sys!(30, shmid as usize, shmaddr as usize, shmflg as usize)
}
#[inline(always)]
pub fn shmctl(shmid: i32, cmd: i32, buf: *mut u8) -> Result<usize, i32> {
    sys!(31, shmid as usize, cmd as usize, buf as usize)
}
#[inline(always)]
pub fn dup(oldfd: i32) -> Result<usize, i32> {
    sys!(32, oldfd as usize)
}
#[inline(always)]
pub fn dup2(oldfd: i32, newfd: i32) -> Result<usize, i32> {
    sys!(33, oldfd as usize, newfd as usize)
}
#[inline(always)]
pub fn pause() -> Result<usize, i32> {
    sys!(34)
}
#[inline(always)]
pub fn nanosleep(req: *const u8, rem: *mut u8) -> Result<usize, i32> {
    sys!(35, req as usize, rem as usize)
}
#[inline(always)]
pub fn getitimer(which: i32, value: *mut u8) -> Result<usize, i32> {
    sys!(36, which as usize, value as usize)
}
#[inline(always)]
pub fn alarm(seconds: u32) -> Result<usize, i32> {
    sys!(37, seconds as usize)
}
#[inline(always)]
pub fn setitimer(which: i32, value: *const u8, ovalue: *mut u8) -> Result<usize, i32> {
    sys!(38, which as usize, value as usize, ovalue as usize)
}
#[inline(always)]
pub fn getpid() -> Result<usize, i32> {
    sys!(39)
}
#[inline(always)]
pub fn sendfile(out_fd: i32, in_fd: i32, offset: *mut usize, count: usize) -> Result<usize, i32> {
    sys!(40, out_fd as usize, in_fd as usize, offset as usize, count)
}
#[inline(always)]
pub fn socket(domain: i32, ty: i32, protocol: i32) -> Result<usize, i32> {
    sys!(41, domain as usize, ty as usize, protocol as usize)
}
#[inline(always)]
pub fn connect(sockfd: i32, addr: *const u8, addrlen: u32) -> Result<usize, i32> {
    sys!(42, sockfd as usize, addr as usize, addrlen as usize)
}
#[inline(always)]
pub fn accept(sockfd: i32, addr: *mut u8, addrlen: *mut u32) -> Result<usize, i32> {
    sys!(43, sockfd as usize, addr as usize, addrlen as usize)
}
#[inline(always)]
pub fn sendto(
    sockfd: i32,
    buf: *const u8,
    len: usize,
    flags: i32,
    dest_addr: *const u8,
    addrlen: u32,
) -> Result<usize, i32> {
    sys!(
        44,
        sockfd as usize,
        buf as usize,
        len,
        flags as usize,
        dest_addr as usize,
        addrlen as usize
    )
}
#[inline(always)]
pub fn recvfrom(
    sockfd: i32,
    buf: *mut u8,
    len: usize,
    flags: i32,
    src_addr: *mut u8,
    addrlen: *mut u32,
) -> Result<usize, i32> {
    sys!(
        45,
        sockfd as usize,
        buf as usize,
        len,
        flags as usize,
        src_addr as usize,
        addrlen as usize
    )
}
#[inline(always)]
pub fn sendmsg(sockfd: i32, msg: *const u8, flags: i32) -> Result<usize, i32> {
    sys!(46, sockfd as usize, msg as usize, flags as usize)
}
#[inline(always)]
pub fn recvmsg(sockfd: i32, msg: *mut u8, flags: i32) -> Result<usize, i32> {
    sys!(47, sockfd as usize, msg as usize, flags as usize)
}
#[inline(always)]
pub fn shutdown(sockfd: i32, how: i32) -> Result<usize, i32> {
    sys!(48, sockfd as usize, how as usize)
}
#[inline(always)]
pub fn bind(sockfd: i32, addr: *const u8, addrlen: u32) -> Result<usize, i32> {
    sys!(49, sockfd as usize, addr as usize, addrlen as usize)
}
#[inline(always)]
pub fn listen(sockfd: i32, backlog: i32) -> Result<usize, i32> {
    sys!(50, sockfd as usize, backlog as usize)
}
#[inline(always)]
pub fn getsockname(sockfd: i32, addr: *mut u8, addrlen: *mut u32) -> Result<usize, i32> {
    sys!(51, sockfd as usize, addr as usize, addrlen as usize)
}
#[inline(always)]
pub fn getpeername(sockfd: i32, addr: *mut u8, addrlen: *mut u32) -> Result<usize, i32> {
    sys!(52, sockfd as usize, addr as usize, addrlen as usize)
}
#[inline(always)]
pub fn socketpair(domain: i32, ty: i32, protocol: i32, sv: *mut i32) -> Result<usize, i32> {
    sys!(
        53,
        domain as usize,
        ty as usize,
        protocol as usize,
        sv as usize
    )
}
#[inline(always)]
pub fn setsockopt(
    sockfd: i32,
    level: i32,
    optname: i32,
    optval: *const u8,
    optlen: u32,
) -> Result<usize, i32> {
    sys!(
        54,
        sockfd as usize,
        level as usize,
        optname as usize,
        optval as usize,
        optlen as usize
    )
}
#[inline(always)]
pub fn getsockopt(
    sockfd: i32,
    level: i32,
    optname: i32,
    optval: *mut u8,
    optlen: *mut u32,
) -> Result<usize, i32> {
    sys!(
        55,
        sockfd as usize,
        level as usize,
        optname as usize,
        optval as usize,
        optlen as usize
    )
}
#[inline(always)]
pub fn clone(
    flags: usize,
    stack: *mut u8,
    ptid: *mut i32,
    ctid: *mut i32,
    tls: usize,
) -> Result<usize, i32> {
    sys!(56, flags, stack as usize, ptid as usize, ctid as usize, tls)
}
#[inline(always)]
pub fn fork() -> Result<usize, i32> {
    sys!(57)
}
#[inline(always)]
pub fn vfork() -> Result<usize, i32> {
    sys!(58)
}
#[inline(always)]
pub fn execve(
    filename: *const u8,
    argv: *const *const u8,
    envp: *const *const u8,
) -> Result<usize, i32> {
    sys!(59, filename as usize, argv as usize, envp as usize)
}
#[inline(always)]
pub fn exit(status: i32) -> ! {
    let _ = sys!(60, status as usize);
    unsafe { core::hint::unreachable_unchecked() }
}
#[inline(always)]
pub fn wait4(pid: i32, status: *mut i32, options: i32, rusage: *mut u8) -> Result<usize, i32> {
    sys!(
        61,
        pid as usize,
        status as usize,
        options as usize,
        rusage as usize
    )
}
#[inline(always)]
pub fn kill(pid: i32, sig: i32) -> Result<usize, i32> {
    sys!(62, pid as usize, sig as usize)
}
#[inline(always)]
pub fn uname(buf: *mut u8) -> Result<usize, i32> {
    sys!(63, buf as usize)
}
#[inline(always)]
pub fn semget(key: i32, nsems: i32, semflg: i32) -> Result<usize, i32> {
    sys!(64, key as usize, nsems as usize, semflg as usize)
}
#[inline(always)]
pub fn semop(semid: i32, sops: *mut u8, nsops: u32) -> Result<usize, i32> {
    sys!(65, semid as usize, sops as usize, nsops as usize)
}
#[inline(always)]
pub fn semctl(semid: i32, semnum: i32, cmd: i32, arg: usize) -> Result<usize, i32> {
    sys!(66, semid as usize, semnum as usize, cmd as usize, arg)
}
#[inline(always)]
pub fn shmdt(shmaddr: *const u8) -> Result<usize, i32> {
    sys!(67, shmaddr as usize)
}
#[inline(always)]
pub fn msgget(key: i32, msgflg: i32) -> Result<usize, i32> {
    sys!(68, key as usize, msgflg as usize)
}
#[inline(always)]
pub fn msgsnd(msqid: i32, msgp: *const u8, msgsz: usize, msgflg: i32) -> Result<usize, i32> {
    sys!(69, msqid as usize, msgp as usize, msgsz, msgflg as usize)
}
#[inline(always)]
pub fn msgrcv(
    msqid: i32,
    msgp: *mut u8,
    msgsz: usize,
    msgtyp: isize,
    msgflg: i32,
) -> Result<usize, i32> {
    sys!(
        70,
        msqid as usize,
        msgp as usize,
        msgsz,
        msgtyp as usize,
        msgflg as usize
    )
}
#[inline(always)]
pub fn msgctl(msqid: i32, cmd: i32, buf: *mut u8) -> Result<usize, i32> {
    sys!(71, msqid as usize, cmd as usize, buf as usize)
}
#[inline(always)]
pub fn fcntl(fd: i32, cmd: i32, arg: usize) -> Result<usize, i32> {
    sys!(72, fd as usize, cmd as usize, arg)
}
#[inline(always)]
pub fn flock(fd: i32, operation: i32) -> Result<usize, i32> {
    sys!(73, fd as usize, operation as usize)
}
#[inline(always)]
pub fn fsync(fd: i32) -> Result<usize, i32> {
    sys!(74, fd as usize)
}
#[inline(always)]
pub fn fdatasync(fd: i32) -> Result<usize, i32> {
    sys!(75, fd as usize)
}
#[inline(always)]
pub fn truncate(filename: *const u8, length: usize) -> Result<usize, i32> {
    sys!(76, filename as usize, length)
}
#[inline(always)]
pub fn ftruncate(fd: i32, length: usize) -> Result<usize, i32> {
    sys!(77, fd as usize, length)
}
#[inline(always)]
pub fn getdents(fd: i32, dirp: *mut u8, count: usize) -> Result<usize, i32> {
    sys!(78, fd as usize, dirp as usize, count)
}
#[inline(always)]
pub fn getcwd(buf: *mut u8, size: usize) -> Result<usize, i32> {
    sys!(79, buf as usize, size)
}
#[inline(always)]
pub fn chdir(filename: *const u8) -> Result<usize, i32> {
    sys!(80, filename as usize)
}
#[inline(always)]
pub fn fchdir(fd: i32) -> Result<usize, i32> {
    sys!(81, fd as usize)
}
#[inline(always)]
pub fn rename(oldname: *const u8, newname: *const u8) -> Result<usize, i32> {
    sys!(82, oldname as usize, newname as usize)
}
#[inline(always)]
pub fn mkdir(pathname: *const u8, mode: u32) -> Result<usize, i32> {
    sys!(83, pathname as usize, mode as usize)
}
#[inline(always)]
pub fn rmdir(pathname: *const u8) -> Result<usize, i32> {
    sys!(84, pathname as usize)
}
#[inline(always)]
pub fn creat(filename: *const u8, mode: u32) -> Result<usize, i32> {
    sys!(85, filename as usize, mode as usize)
}
#[inline(always)]
pub fn link(oldname: *const u8, newname: *const u8) -> Result<usize, i32> {
    sys!(86, oldname as usize, newname as usize)
}
#[inline(always)]
pub fn unlink(pathname: *const u8) -> Result<usize, i32> {
    sys!(87, pathname as usize)
}
#[inline(always)]
pub fn symlink(oldname: *const u8, newname: *const u8) -> Result<usize, i32> {
    sys!(88, oldname as usize, newname as usize)
}
#[inline(always)]
pub fn readlink(filename: *const u8, buf: *mut u8, bufsiz: usize) -> Result<usize, i32> {
    sys!(89, filename as usize, buf as usize, bufsiz)
}
#[inline(always)]
pub fn chmod(filename: *const u8, mode: u32) -> Result<usize, i32> {
    sys!(90, filename as usize, mode as usize)
}
#[inline(always)]
pub fn fchmod(fd: i32, mode: u32) -> Result<usize, i32> {
    sys!(91, fd as usize, mode as usize)
}
#[inline(always)]
pub fn chown(filename: *const u8, user: u32, group: u32) -> Result<usize, i32> {
    sys!(92, filename as usize, user as usize, group as usize)
}
#[inline(always)]
pub fn fchown(fd: i32, user: u32, group: u32) -> Result<usize, i32> {
    sys!(93, fd as usize, user as usize, group as usize)
}
#[inline(always)]
pub fn lchown(filename: *const u8, user: u32, group: u32) -> Result<usize, i32> {
    sys!(94, filename as usize, user as usize, group as usize)
}
#[inline(always)]
pub fn umask(mask: u32) -> Result<usize, i32> {
    sys!(95, mask as usize)
}
#[inline(always)]
pub fn gettimeofday(tv: *mut u8, tz: *mut u8) -> Result<usize, i32> {
    sys!(96, tv as usize, tz as usize)
}
#[inline(always)]
pub fn getrlimit(resource: i32, rlim: *mut u8) -> Result<usize, i32> {
    sys!(97, resource as usize, rlim as usize)
}
#[inline(always)]
pub fn getrusage(who: i32, usage: *mut u8) -> Result<usize, i32> {
    sys!(98, who as usize, usage as usize)
}
#[inline(always)]
pub fn sysinfo(info: *mut u8) -> Result<usize, i32> {
    sys!(99, info as usize)
}
#[inline(always)]
pub fn times(buf: *mut u8) -> Result<usize, i32> {
    sys!(100, buf as usize)
}
#[inline(always)]
pub fn ptrace(request: i64, pid: i64, addr: usize, data: usize) -> Result<usize, i32> {
    sys!(101, request as usize, pid as usize, addr, data)
}
#[inline(always)]
pub fn getuid() -> Result<usize, i32> {
    sys!(102)
}
#[inline(always)]
pub fn syslog(type_: i32, buf: *mut u8, len: i32) -> Result<usize, i32> {
    sys!(103, type_ as usize, buf as usize, len as usize)
}
#[inline(always)]
pub fn getgid() -> Result<usize, i32> {
    sys!(104)
}
#[inline(always)]
pub fn setuid(uid: u32) -> Result<usize, i32> {
    sys!(105, uid as usize)
}
#[inline(always)]
pub fn setgid(gid: u32) -> Result<usize, i32> {
    sys!(106, gid as usize)
}
#[inline(always)]
pub fn geteuid() -> Result<usize, i32> {
    sys!(107)
}
#[inline(always)]
pub fn getegid() -> Result<usize, i32> {
    sys!(108)
}
#[inline(always)]
pub fn setpgid(pid: i32, pgid: i32) -> Result<usize, i32> {
    sys!(109, pid as usize, pgid as usize)
}
#[inline(always)]
pub fn getppid() -> Result<usize, i32> {
    sys!(110)
}
#[inline(always)]
pub fn getpgrp() -> Result<usize, i32> {
    sys!(111)
}
#[inline(always)]
pub fn setsid() -> Result<usize, i32> {
    sys!(112)
}
#[inline(always)]
pub fn setreuid(ruid: u32, euid: u32) -> Result<usize, i32> {
    sys!(113, ruid as usize, euid as usize)
}
#[inline(always)]
pub fn setregid(rgid: u32, egid: u32) -> Result<usize, i32> {
    sys!(114, rgid as usize, egid as usize)
}
#[inline(always)]
pub fn getgroups(size: i32, list: *mut u32) -> Result<usize, i32> {
    sys!(115, size as usize, list as usize)
}
#[inline(always)]
pub fn setgroups(size: i32, list: *const u32) -> Result<usize, i32> {
    sys!(116, size as usize, list as usize)
}
#[inline(always)]
pub fn setresuid(ruid: u32, euid: u32, suid: u32) -> Result<usize, i32> {
    sys!(117, ruid as usize, euid as usize, suid as usize)
}
#[inline(always)]
pub fn getresuid(ruid: *mut u32, euid: *mut u32, suid: *mut u32) -> Result<usize, i32> {
    sys!(118, ruid as usize, euid as usize, suid as usize)
}
#[inline(always)]
pub fn setresgid(rgid: u32, egid: u32, sgid: u32) -> Result<usize, i32> {
    sys!(119, rgid as usize, egid as usize, sgid as usize)
}
#[inline(always)]
pub fn getresgid(rgid: *mut u32, egid: *mut u32, sgid: *mut u32) -> Result<usize, i32> {
    sys!(120, rgid as usize, egid as usize, sgid as usize)
}
#[inline(always)]
pub fn getpgid(pid: i32) -> Result<usize, i32> {
    sys!(121, pid as usize)
}
#[inline(always)]
pub fn setfsuid(uid: u32) -> Result<usize, i32> {
    sys!(122, uid as usize)
}
#[inline(always)]
pub fn setfsgid(gid: u32) -> Result<usize, i32> {
    sys!(123, gid as usize)
}
#[inline(always)]
pub fn getsid(pid: i32) -> Result<usize, i32> {
    sys!(124, pid as usize)
}
#[inline(always)]
pub fn capget(header: *mut u8, dataptr: *mut u8) -> Result<usize, i32> {
    sys!(125, header as usize, dataptr as usize)
}
#[inline(always)]
pub fn capset(header: *mut u8, dataptr: *const u8) -> Result<usize, i32> {
    sys!(126, header as usize, dataptr as usize)
}
#[inline(always)]
pub fn rt_sigpending(set: *mut u8, sigsetsize: usize) -> Result<usize, i32> {
    sys!(127, set as usize, sigsetsize)
}
#[inline(always)]
pub fn rt_sigtimedwait(
    set: *const u8,
    info: *mut u8,
    timeout: *const u8,
    sigsetsize: usize,
) -> Result<usize, i32> {
    sys!(
        128,
        set as usize,
        info as usize,
        timeout as usize,
        sigsetsize
    )
}
#[inline(always)]
pub fn rt_sigqueueinfo(pid: i32, sig: i32, info: *const u8) -> Result<usize, i32> {
    sys!(129, pid as usize, sig as usize, info as usize)
}
#[inline(always)]
pub fn rt_sigsuspend(set: *const u8, sigsetsize: usize) -> Result<usize, i32> {
    sys!(130, set as usize, sigsetsize)
}
#[inline(always)]
pub fn sigaltstack(ss: *const u8, old_ss: *mut u8) -> Result<usize, i32> {
    sys!(131, ss as usize, old_ss as usize)
}
#[inline(always)]
pub fn utimes(filename: *const u8, times: *const u8) -> Result<usize, i32> {
    sys!(132, filename as usize, times as usize)
}
#[inline(always)]
pub fn mknod(filename: *const u8, mode: u32, dev: usize) -> Result<usize, i32> {
    sys!(133, filename as usize, mode as usize, dev)
}
#[inline(always)]
pub fn personality(personality: u32) -> Result<usize, i32> {
    sys!(135, personality as usize)
}
#[inline(always)]
pub fn ustat(dev: usize, ubuff: *mut u8) -> Result<usize, i32> {
    sys!(136, dev, ubuff as usize)
}
#[inline(always)]
pub fn statfs(path: *const u8, buf: *mut u8) -> Result<usize, i32> {
    sys!(137, path as usize, buf as usize)
}
#[inline(always)]
pub fn fstatfs(fd: i32, buf: *mut u8) -> Result<usize, i32> {
    sys!(138, fd as usize, buf as usize)
}
#[inline(always)]
pub fn sysfs(option: i32, arg1: usize, arg2: usize) -> Result<usize, i32> {
    sys!(139, option as usize, arg1, arg2)
}
#[inline(always)]
pub fn getpriority(which: i32, who: i32) -> Result<usize, i32> {
    sys!(140, which as usize, who as usize)
}
#[inline(always)]
pub fn setpriority(which: i32, who: i32, prio: i32) -> Result<usize, i32> {
    sys!(141, which as usize, who as usize, prio as usize)
}
#[inline(always)]
pub fn sched_setparam(pid: i32, p: *const u8) -> Result<usize, i32> {
    sys!(142, pid as usize, p as usize)
}
#[inline(always)]
pub fn sched_getparam(pid: i32, p: *mut u8) -> Result<usize, i32> {
    sys!(143, pid as usize, p as usize)
}
#[inline(always)]
pub fn sched_setscheduler(pid: i32, policy: i32, p: *const u8) -> Result<usize, i32> {
    sys!(144, pid as usize, policy as usize, p as usize)
}
#[inline(always)]
pub fn sched_getscheduler(pid: i32) -> Result<usize, i32> {
    sys!(145, pid as usize)
}
#[inline(always)]
pub fn sched_get_priority_max(policy: i32) -> Result<usize, i32> {
    sys!(146, policy as usize)
}
#[inline(always)]
pub fn sched_get_priority_min(policy: i32) -> Result<usize, i32> {
    sys!(147, policy as usize)
}
#[inline(always)]
pub fn sched_rr_get_interval(pid: i32, tp: *mut u8) -> Result<usize, i32> {
    sys!(148, pid as usize, tp as usize)
}
#[inline(always)]
pub fn mlock(addr: *const u8, len: usize) -> Result<usize, i32> {
    sys!(149, addr as usize, len)
}
#[inline(always)]
pub fn munlock(addr: *const u8, len: usize) -> Result<usize, i32> {
    sys!(150, addr as usize, len)
}
#[inline(always)]
pub fn mlockall(flags: i32) -> Result<usize, i32> {
    sys!(151, flags as usize)
}
#[inline(always)]
pub fn munlockall() -> Result<usize, i32> {
    sys!(152)
}
#[inline(always)]
pub fn vhangup() -> Result<usize, i32> {
    sys!(153)
}
#[inline(always)]
pub fn modify_ldt(func: i32, ptr: *mut u8, bytecount: usize) -> Result<usize, i32> {
    sys!(154, func as usize, ptr as usize, bytecount)
}
#[inline(always)]
pub fn pivot_root(new_root: *const u8, put_old: *const u8) -> Result<usize, i32> {
    sys!(155, new_root as usize, put_old as usize)
}
#[inline(always)]
pub fn _sysctl(args: *mut u8) -> Result<usize, i32> {
    sys!(156, args as usize)
}
#[inline(always)]
pub fn prctl(
    option: i32,
    arg2: usize,
    arg3: usize,
    arg4: usize,
    arg5: usize,
) -> Result<usize, i32> {
    sys!(157, option as usize, arg2, arg3, arg4, arg5)
}
#[inline(always)]
pub fn arch_prctl(task: i32, addr: usize) -> Result<usize, i32> {
    sys!(158, task as usize, addr)
}
#[inline(always)]
pub fn adjtimex(buf: *mut u8) -> Result<usize, i32> {
    sys!(159, buf as usize)
}
#[inline(always)]
pub fn setrlimit(resource: i32, rlim: *const u8) -> Result<usize, i32> {
    sys!(160, resource as usize, rlim as usize)
}
#[inline(always)]
pub fn chroot(filename: *const u8) -> Result<usize, i32> {
    sys!(161, filename as usize)
}
#[inline(always)]
pub fn sync() -> Result<usize, i32> {
    sys!(162)
}
#[inline(always)]
pub fn acct(filename: *const u8) -> Result<usize, i32> {
    sys!(163, filename as usize)
}
#[inline(always)]
pub fn settimeofday(tv: *const u8, tz: *const u8) -> Result<usize, i32> {
    sys!(164, tv as usize, tz as usize)
}
#[inline(always)]
pub fn mount(
    dev_name: *const u8,
    dir_name: *const u8,
    type_: *const u8,
    flags: usize,
    data: *const u8,
) -> Result<usize, i32> {
    sys!(
        165,
        dev_name as usize,
        dir_name as usize,
        type_ as usize,
        flags,
        data as usize
    )
}
#[inline(always)]
pub fn umount2(target: *const u8, flags: i32) -> Result<usize, i32> {
    sys!(166, target as usize, flags as usize)
}
#[inline(always)]
pub fn swapon(specialfile: *const u8, swapflags: i32) -> Result<usize, i32> {
    sys!(167, specialfile as usize, swapflags as usize)
}
#[inline(always)]
pub fn swapoff(specialfile: *const u8) -> Result<usize, i32> {
    sys!(168, specialfile as usize)
}
#[inline(always)]
pub fn reboot(magic1: i32, magic2: i32, cmd: i32, arg: *mut u8) -> Result<usize, i32> {
    sys!(
        169,
        magic1 as usize,
        magic2 as usize,
        cmd as usize,
        arg as usize
    )
}
#[inline(always)]
pub fn sethostname(name: *const u8, len: usize) -> Result<usize, i32> {
    sys!(170, name as usize, len)
}
#[inline(always)]
pub fn setdomainname(name: *const u8, len: usize) -> Result<usize, i32> {
    sys!(171, name as usize, len)
}
#[inline(always)]
pub fn iopl(level: i32) -> Result<usize, i32> {
    sys!(172, level as usize)
}
#[inline(always)]
pub fn ioperm(from: usize, num: usize, turn_on: i32) -> Result<usize, i32> {
    sys!(173, from, num, turn_on as usize)
}
#[inline(always)]
pub fn create_module(name: *const u8, size: usize) -> Result<usize, i32> {
    sys!(174, name as usize, size)
}
#[inline(always)]
pub fn init_module(
    module_image: *const u8,
    len: usize,
    param_values: *const u8,
) -> Result<usize, i32> {
    sys!(175, module_image as usize, len, param_values as usize)
}
#[inline(always)]
pub fn delete_module(name: *const u8, flags: i32) -> Result<usize, i32> {
    sys!(176, name as usize, flags as usize)
}
#[inline(always)]
pub fn get_kernel_syms(table: *mut u8) -> Result<usize, i32> {
    sys!(177, table as usize)
}
#[inline(always)]
pub fn query_module(
    name: *const u8,
    which: i32,
    buf: *mut u8,
    bufsize: usize,
    retval: *mut usize,
) -> Result<usize, i32> {
    sys!(
        178,
        name as usize,
        which as usize,
        buf as usize,
        bufsize,
        retval as usize
    )
}
#[inline(always)]
pub fn quotactl(cmd: i32, special: *const u8, id: i32, addr: *mut u8) -> Result<usize, i32> {
    sys!(
        179,
        cmd as usize,
        special as usize,
        id as usize,
        addr as usize
    )
}
#[inline(always)]
pub fn nfsservctl(cmd: i32, argp: *mut u8, resp: *mut u8) -> Result<usize, i32> {
    sys!(180, cmd as usize, argp as usize, resp as usize)
}
#[inline(always)]
pub fn getpmsg() -> Result<usize, i32> {
    sys!(181)
}
#[inline(always)]
pub fn putpmsg() -> Result<usize, i32> {
    sys!(182)
}
#[inline(always)]
pub fn afs_syscall() -> Result<usize, i32> {
    sys!(183)
}
#[inline(always)]
pub fn tuxcall() -> Result<usize, i32> {
    sys!(184)
}
#[inline(always)]
pub fn security() -> Result<usize, i32> {
    sys!(185)
}
#[inline(always)]
pub fn gettid() -> Result<usize, i32> {
    sys!(186)
}
#[inline(always)]
pub fn readahead(fd: i32, offset: usize, count: usize) -> Result<usize, i32> {
    sys!(187, fd as usize, offset, count)
}
#[inline(always)]
pub fn setxattr(
    path: *const u8,
    name: *const u8,
    value: *const u8,
    size: usize,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        188,
        path as usize,
        name as usize,
        value as usize,
        size,
        flags as usize
    )
}
#[inline(always)]
pub fn lsetxattr(
    path: *const u8,
    name: *const u8,
    value: *const u8,
    size: usize,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        189,
        path as usize,
        name as usize,
        value as usize,
        size,
        flags as usize
    )
}
#[inline(always)]
pub fn fsetxattr(
    fd: i32,
    name: *const u8,
    value: *const u8,
    size: usize,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        190,
        fd as usize,
        name as usize,
        value as usize,
        size,
        flags as usize
    )
}
#[inline(always)]
pub fn getxattr(
    path: *const u8,
    name: *const u8,
    value: *mut u8,
    size: usize,
) -> Result<usize, i32> {
    sys!(191, path as usize, name as usize, value as usize, size)
}
#[inline(always)]
pub fn lgetxattr(
    path: *const u8,
    name: *const u8,
    value: *mut u8,
    size: usize,
) -> Result<usize, i32> {
    sys!(192, path as usize, name as usize, value as usize, size)
}
#[inline(always)]
pub fn fgetxattr(fd: i32, name: *const u8, value: *mut u8, size: usize) -> Result<usize, i32> {
    sys!(193, fd as usize, name as usize, value as usize, size)
}
#[inline(always)]
pub fn listxattr(path: *const u8, list: *mut u8, size: usize) -> Result<usize, i32> {
    sys!(194, path as usize, list as usize, size)
}
#[inline(always)]
pub fn llistxattr(path: *const u8, list: *mut u8, size: usize) -> Result<usize, i32> {
    sys!(195, path as usize, list as usize, size)
}
#[inline(always)]
pub fn flistxattr(fd: i32, list: *mut u8, size: usize) -> Result<usize, i32> {
    sys!(196, fd as usize, list as usize, size)
}
#[inline(always)]
pub fn removexattr(path: *const u8, name: *const u8) -> Result<usize, i32> {
    sys!(197, path as usize, name as usize)
}
#[inline(always)]
pub fn lremovexattr(path: *const u8, name: *const u8) -> Result<usize, i32> {
    sys!(198, path as usize, name as usize)
}
#[inline(always)]
pub fn fremovexattr(fd: i32, name: *const u8) -> Result<usize, i32> {
    sys!(199, fd as usize, name as usize)
}
#[inline(always)]
pub fn tkill(pid: i32, sig: i32) -> Result<usize, i32> {
    sys!(200, pid as usize, sig as usize)
}
#[inline(always)]
pub fn time(tloc: *mut usize) -> Result<usize, i32> {
    sys!(201, tloc as usize)
}
#[inline(always)]
pub fn futex(
    uaddr: *mut u32,
    op: i32,
    val: u32,
    timeout: *const u8,
    uaddr2: *mut u32,
    val3: u32,
) -> Result<usize, i32> {
    sys!(
        202,
        uaddr as usize,
        op as usize,
        val as usize,
        timeout as usize,
        uaddr2 as usize,
        val3 as usize
    )
}
#[inline(always)]
pub fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u8) -> Result<usize, i32> {
    sys!(203, pid as usize, cpusetsize, mask as usize)
}
#[inline(always)]
pub fn sched_getaffinity(pid: i32, cpusetsize: usize, mask: *mut u8) -> Result<usize, i32> {
    sys!(204, pid as usize, cpusetsize, mask as usize)
}
#[inline(always)]
pub fn set_thread_area(u_info: *mut u8) -> Result<usize, i32> {
    sys!(205, u_info as usize)
}
#[inline(always)]
pub fn io_setup(nr_events: u32, ctxp: *mut usize) -> Result<usize, i32> {
    sys!(206, nr_events as usize, ctxp as usize)
}
#[inline(always)]
pub fn io_destroy(ctx_id: usize) -> Result<usize, i32> {
    sys!(207, ctx_id)
}
#[inline(always)]
pub fn io_getevents(
    ctx_id: usize,
    min_nr: i64,
    nr: i64,
    events: *mut u8,
    timeout: *const u8,
) -> Result<usize, i32> {
    sys!(
        208,
        ctx_id,
        min_nr as usize,
        nr as usize,
        events as usize,
        timeout as usize
    )
}
#[inline(always)]
pub fn io_submit(ctx_id: usize, nr: i64, iocbpp: *mut usize) -> Result<usize, i32> {
    sys!(209, ctx_id, nr as usize, iocbpp as usize)
}
#[inline(always)]
pub fn io_cancel(ctx_id: usize, iocb: *mut u8, result: *mut u8) -> Result<usize, i32> {
    sys!(210, ctx_id, iocb as usize, result as usize)
}
#[inline(always)]
pub fn get_thread_area(u_info: *mut u8) -> Result<usize, i32> {
    sys!(211, u_info as usize)
}
#[inline(always)]
pub fn lookup_dcookie(cookie64: u64, buf: *mut u8, len: usize) -> Result<usize, i32> {
    sys!(212, cookie64 as usize, buf as usize, len)
}
#[inline(always)]
pub fn epoll_create(size: i32) -> Result<usize, i32> {
    sys!(213, size as usize)
}
#[inline(always)]
pub fn epoll_ctl_old(epfd: i32, op: i32, fd: i32, event: *mut u8) -> Result<usize, i32> {
    sys!(214, epfd as usize, op as usize, fd as usize, event as usize)
}
#[inline(always)]
pub fn epoll_wait_old(
    epfd: i32,
    events: *mut u8,
    maxevents: i32,
    timeout: i32,
) -> Result<usize, i32> {
    sys!(
        215,
        epfd as usize,
        events as usize,
        maxevents as usize,
        timeout as usize
    )
}
#[inline(always)]
pub fn remap_file_pages(
    addr: *mut u8,
    size: usize,
    prot: i32,
    pgoff: usize,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        216,
        addr as usize,
        size,
        prot as usize,
        pgoff,
        flags as usize
    )
}
#[inline(always)]
pub fn getdents64(fd: i32, dirp: *mut u8, count: usize) -> Result<usize, i32> {
    sys!(217, fd as usize, dirp as usize, count)
}
#[inline(always)]
pub fn set_tid_address(tidptr: *mut i32) -> Result<usize, i32> {
    sys!(218, tidptr as usize)
}
#[inline(always)]
pub fn restart_syscall() -> Result<usize, i32> {
    sys!(219)
}
#[inline(always)]
pub fn semtimedop(semid: i32, sops: *mut u8, nsops: u32, timeout: *const u8) -> Result<usize, i32> {
    sys!(
        220,
        semid as usize,
        sops as usize,
        nsops as usize,
        timeout as usize
    )
}
#[inline(always)]
pub fn fadvise64(fd: i32, offset: usize, len: usize, advice: i32) -> Result<usize, i32> {
    sys!(221, fd as usize, offset, len, advice as usize)
}
#[inline(always)]
pub fn timer_create(
    which_clock: i32,
    timer_event_spec: *mut u8,
    created_timer_id: *mut usize,
) -> Result<usize, i32> {
    sys!(
        222,
        which_clock as usize,
        timer_event_spec as usize,
        created_timer_id as usize
    )
}
#[inline(always)]
pub fn timer_settime(
    timer_id: usize,
    flags: i32,
    new_value: *const u8,
    old_value: *mut u8,
) -> Result<usize, i32> {
    sys!(
        223,
        timer_id,
        flags as usize,
        new_value as usize,
        old_value as usize
    )
}
#[inline(always)]
pub fn timer_gettime(timer_id: usize, setting: *mut u8) -> Result<usize, i32> {
    sys!(224, timer_id, setting as usize)
}
#[inline(always)]
pub fn timer_getoverrun(timer_id: usize) -> Result<usize, i32> {
    sys!(225, timer_id)
}
#[inline(always)]
pub fn timer_delete(timer_id: usize) -> Result<usize, i32> {
    sys!(226, timer_id)
}
#[inline(always)]
pub fn clock_settime(clk_id: i32, tp: *const u8) -> Result<usize, i32> {
    sys!(227, clk_id as usize, tp as usize)
}
#[inline(always)]
pub fn clock_gettime(clk_id: i32, tp: *mut u8) -> Result<usize, i32> {
    sys!(228, clk_id as usize, tp as usize)
}
#[inline(always)]
pub fn clock_getres(clk_id: i32, tp: *mut u8) -> Result<usize, i32> {
    sys!(229, clk_id as usize, tp as usize)
}
#[inline(always)]
pub fn clock_nanosleep(
    clk_id: i32,
    flags: i32,
    req: *const u8,
    rem: *mut u8,
) -> Result<usize, i32> {
    sys!(
        230,
        clk_id as usize,
        flags as usize,
        req as usize,
        rem as usize
    )
}
#[inline(always)]
pub fn exit_group(status: i32) -> ! {
    let _ = sys!(231, status as usize);
    unsafe { core::hint::unreachable_unchecked() }
}
#[inline(always)]
pub fn epoll_wait(epfd: i32, events: *mut u8, maxevents: i32, timeout: i32) -> Result<usize, i32> {
    sys!(
        232,
        epfd as usize,
        events as usize,
        maxevents as usize,
        timeout as usize
    )
}
#[inline(always)]
pub fn epoll_ctl(epfd: i32, op: i32, fd: i32, event: *mut u8) -> Result<usize, i32> {
    sys!(233, epfd as usize, op as usize, fd as usize, event as usize)
}
#[inline(always)]
pub fn tgkill(tgid: i32, pid: i32, sig: i32) -> Result<usize, i32> {
    sys!(234, tgid as usize, pid as usize, sig as usize)
}
#[inline(always)]
pub fn utimes_sys(filename: *const u8, tv: *const u8) -> Result<usize, i32> {
    sys!(235, filename as usize, tv as usize)
}
#[inline(always)]
pub fn vserver() -> Result<usize, i32> {
    sys!(236)
}
#[inline(always)]
pub fn mbind(
    addr: *mut u8,
    len: usize,
    mode: i32,
    nodemask: *const u32,
    maxnode: usize,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        237,
        addr as usize,
        len,
        mode as usize,
        nodemask as usize,
        maxnode,
        flags as usize
    )
}
#[inline(always)]
pub fn set_mempolicy(mode: i32, nodemask: *const u32, maxnode: usize) -> Result<usize, i32> {
    sys!(238, mode as usize, nodemask as usize, maxnode)
}
#[inline(always)]
pub fn get_mempolicy(
    policy: *mut i32,
    nodemask: *mut u32,
    maxnode: usize,
    addr: *const u8,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        239,
        policy as usize,
        nodemask as usize,
        maxnode,
        addr as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn mq_open(name: *const u8, oflag: i32, mode: u32, attr: *const u8) -> Result<usize, i32> {
    sys!(
        240,
        name as usize,
        oflag as usize,
        mode as usize,
        attr as usize
    )
}
#[inline(always)]
pub fn mq_unlink(name: *const u8) -> Result<usize, i32> {
    sys!(241, name as usize)
}
#[inline(always)]
pub fn mq_timedsend(
    mqdes: i32,
    msg_ptr: *const u8,
    msg_len: usize,
    msg_prio: u32,
    abs_timeout: *const u8,
) -> Result<usize, i32> {
    sys!(
        242,
        mqdes as usize,
        msg_ptr as usize,
        msg_len,
        msg_prio as usize,
        abs_timeout as usize
    )
}
#[inline(always)]
pub fn mq_timedreceive(
    mqdes: i32,
    msg_ptr: *mut u8,
    msg_len: usize,
    msg_prio: *mut u32,
    abs_timeout: *const u8,
) -> Result<usize, i32> {
    sys!(
        243,
        mqdes as usize,
        msg_ptr as usize,
        msg_len,
        msg_prio as usize,
        abs_timeout as usize
    )
}
#[inline(always)]
pub fn mq_notify(mqdes: i32, notification: *const u8) -> Result<usize, i32> {
    sys!(244, mqdes as usize, notification as usize)
}
#[inline(always)]
pub fn mq_getsetattr(mqdes: i32, newattr: *const u8, oldattr: *mut u8) -> Result<usize, i32> {
    sys!(245, mqdes as usize, newattr as usize, oldattr as usize)
}
#[inline(always)]
pub fn kexec_load(
    entry: usize,
    nr_segments: usize,
    segments: *const u8,
    flags: usize,
) -> Result<usize, i32> {
    sys!(246, entry, nr_segments, segments as usize, flags)
}
#[inline(always)]
pub fn waitid(
    which: i32,
    pid: i32,
    infop: *mut u8,
    options: i32,
    rusage: *mut u8,
) -> Result<usize, i32> {
    sys!(
        247,
        which as usize,
        pid as usize,
        infop as usize,
        options as usize,
        rusage as usize
    )
}
#[inline(always)]
pub fn add_key(
    type_: *const u8,
    description: *const u8,
    payload: *const u8,
    plen: usize,
    ringid: i32,
) -> Result<usize, i32> {
    sys!(
        248,
        type_ as usize,
        description as usize,
        payload as usize,
        plen,
        ringid as usize
    )
}
#[inline(always)]
pub fn request_key(
    type_: *const u8,
    description: *const u8,
    callout_info: *const u8,
    destringid: i32,
) -> Result<usize, i32> {
    sys!(
        249,
        type_ as usize,
        description as usize,
        callout_info as usize,
        destringid as usize
    )
}
#[inline(always)]
pub fn keyctl(cmd: i32, arg2: usize, arg3: usize, arg4: usize, arg5: usize) -> Result<usize, i32> {
    sys!(250, cmd as usize, arg2, arg3, arg4, arg5)
}
#[inline(always)]
pub fn ioprio_set(which: i32, who: i32, ioprio: i32) -> Result<usize, i32> {
    sys!(251, which as usize, who as usize, ioprio as usize)
}
#[inline(always)]
pub fn ioprio_get(which: i32, who: i32) -> Result<usize, i32> {
    sys!(252, which as usize, who as usize)
}
#[inline(always)]
pub fn inotify_init() -> Result<usize, i32> {
    sys!(253)
}
#[inline(always)]
pub fn inotify_add_watch(fd: i32, pathname: *const u8, mask: u32) -> Result<usize, i32> {
    sys!(254, fd as usize, pathname as usize, mask as usize)
}
#[inline(always)]
pub fn inotify_rm_watch(fd: i32, wd: i32) -> Result<usize, i32> {
    sys!(255, fd as usize, wd as usize)
}
#[inline(always)]
pub fn migrate_pages(
    pid: i32,
    maxnode: usize,
    old_nodes: *const u32,
    new_nodes: *const u32,
) -> Result<usize, i32> {
    sys!(
        256,
        pid as usize,
        maxnode,
        old_nodes as usize,
        new_nodes as usize
    )
}
#[inline(always)]
pub fn openat(dirfd: i32, pathname: *const u8, flags: i32, mode: u32) -> Result<usize, i32> {
    sys!(
        257,
        dirfd as usize,
        pathname as usize,
        flags as usize,
        mode as usize
    )
}
#[inline(always)]
pub fn mkdirat(dirfd: i32, pathname: *const u8, mode: u32) -> Result<usize, i32> {
    sys!(258, dirfd as usize, pathname as usize, mode as usize)
}
#[inline(always)]
pub fn mknodat(dirfd: i32, pathname: *const u8, mode: u32, dev: usize) -> Result<usize, i32> {
    sys!(259, dirfd as usize, pathname as usize, mode as usize, dev)
}
#[inline(always)]
pub fn fchownat(
    dirfd: i32,
    filename: *const u8,
    user: u32,
    group: u32,
    flag: i32,
) -> Result<usize, i32> {
    sys!(
        260,
        dirfd as usize,
        filename as usize,
        user as usize,
        group as usize,
        flag as usize
    )
}
#[inline(always)]
pub fn futimesat(dirfd: i32, filename: *const u8, utimes: *const u8) -> Result<usize, i32> {
    sys!(261, dirfd as usize, filename as usize, utimes as usize)
}
#[inline(always)]
pub fn newfstatat(
    dirfd: i32,
    filename: *const u8,
    statbuf: *mut u8,
    flag: i32,
) -> Result<usize, i32> {
    sys!(
        262,
        dirfd as usize,
        filename as usize,
        statbuf as usize,
        flag as usize
    )
}
#[inline(always)]
pub fn unlinkat(dirfd: i32, pathname: *const u8, flag: i32) -> Result<usize, i32> {
    sys!(263, dirfd as usize, pathname as usize, flag as usize)
}
#[inline(always)]
pub fn renameat(
    olddirfd: i32,
    oldpath: *const u8,
    newdirfd: i32,
    newpath: *const u8,
) -> Result<usize, i32> {
    sys!(
        264,
        olddirfd as usize,
        oldpath as usize,
        newdirfd as usize,
        newpath as usize
    )
}
#[inline(always)]
pub fn linkat(
    olddirfd: i32,
    oldpath: *const u8,
    newdirfd: i32,
    newpath: *const u8,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        265,
        olddirfd as usize,
        oldpath as usize,
        newdirfd as usize,
        newpath as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn symlinkat(oldpath: *const u8, newdirfd: i32, newpath: *const u8) -> Result<usize, i32> {
    sys!(266, oldpath as usize, newdirfd as usize, newpath as usize)
}
#[inline(always)]
pub fn readlinkat(
    dirfd: i32,
    pathname: *const u8,
    buf: *mut u8,
    bufsiz: usize,
) -> Result<usize, i32> {
    sys!(267, dirfd as usize, pathname as usize, buf as usize, bufsiz)
}
#[inline(always)]
pub fn fchmodat(dirfd: i32, filename: *const u8, mode: u32) -> Result<usize, i32> {
    sys!(268, dirfd as usize, filename as usize, mode as usize)
}
#[inline(always)]
pub fn faccessat(dirfd: i32, filename: *const u8, mode: i32, flag: i32) -> Result<usize, i32> {
    sys!(
        269,
        dirfd as usize,
        filename as usize,
        mode as usize,
        flag as usize
    )
}
#[inline(always)]
pub fn pselect6(
    n: i32,
    inp: *mut u8,
    outp: *mut u8,
    exp: *mut u8,
    tsp: *const u8,
    sigmask: *const u8,
) -> Result<usize, i32> {
    sys!(
        270,
        n as usize,
        inp as usize,
        outp as usize,
        exp as usize,
        tsp as usize,
        sigmask as usize
    )
}
#[inline(always)]
pub fn ppoll(fds: *mut u8, nfds: u32, tmo_p: *const u8, sigmask: *const u8) -> Result<usize, i32> {
    sys!(
        271,
        fds as usize,
        nfds as usize,
        tmo_p as usize,
        sigmask as usize
    )
}
#[inline(always)]
pub fn unshare(flags: i32) -> Result<usize, i32> {
    sys!(272, flags as usize)
}
#[inline(always)]
pub fn set_robust_list(head: *mut u8, len: usize) -> Result<usize, i32> {
    sys!(273, head as usize, len)
}
#[inline(always)]
pub fn get_robust_list(pid: i32, head: *mut usize, len_p: *mut usize) -> Result<usize, i32> {
    sys!(274, pid as usize, head as usize, len_p as usize)
}
#[inline(always)]
pub fn splice(
    fd_in: i32,
    off_in: *mut usize,
    fd_out: i32,
    off_out: *mut usize,
    len: usize,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        275,
        fd_in as usize,
        off_in as usize,
        fd_out as usize,
        off_out as usize,
        len,
        flags as usize
    )
}
#[inline(always)]
pub fn tee(fd_in: i32, fd_out: i32, len: usize, flags: u32) -> Result<usize, i32> {
    sys!(276, fd_in as usize, fd_out as usize, len, flags as usize)
}
#[inline(always)]
pub fn sync_file_range(fd: i32, offset: usize, nbytes: usize, flags: u32) -> Result<usize, i32> {
    sys!(277, fd as usize, offset, nbytes, flags as usize)
}
#[inline(always)]
pub fn vmsplice(fd: i32, iov: *const u8, nr_segs: usize, flags: u32) -> Result<usize, i32> {
    sys!(278, fd as usize, iov as usize, nr_segs, flags as usize)
}
#[inline(always)]
pub fn move_pages(
    pid: i32,
    count: usize,
    pages: *mut *mut u8,
    nodes: *const i32,
    status: *mut i32,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        279,
        pid as usize,
        count,
        pages as usize,
        nodes as usize,
        status as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn utimensat(
    dirfd: i32,
    filename: *const u8,
    utimes: *const u8,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        280,
        dirfd as usize,
        filename as usize,
        utimes as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn epoll_pwait(
    epfd: i32,
    events: *mut u8,
    maxevents: i32,
    timeout: i32,
    sigmask: *const u8,
    sigsetsize: usize,
) -> Result<usize, i32> {
    sys!(
        281,
        epfd as usize,
        events as usize,
        maxevents as usize,
        timeout as usize,
        sigmask as usize,
        sigsetsize
    )
}
#[inline(always)]
pub fn timerfd_create(clockid: i32, flags: i32) -> Result<usize, i32> {
    sys!(282, clockid as usize, flags as usize)
}
#[inline(always)]
pub fn timerfd_settime(fd: i32, flags: i32, utmr: *const u8, otmr: *mut u8) -> Result<usize, i32> {
    sys!(
        286,
        fd as usize,
        flags as usize,
        utmr as usize,
        otmr as usize
    )
}
#[inline(always)]
pub fn timerfd_gettime(fd: i32, otmr: *mut u8) -> Result<usize, i32> {
    sys!(287, fd as usize, otmr as usize)
}
#[inline(always)]
pub fn accept4(sockfd: i32, addr: *mut u8, addrlen: *mut u32, flags: i32) -> Result<usize, i32> {
    sys!(
        288,
        sockfd as usize,
        addr as usize,
        addrlen as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn signalfd4(
    ufd: i32,
    user_mask: *const u8,
    sizemask: usize,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        289,
        ufd as usize,
        user_mask as usize,
        sizemask,
        flags as usize
    )
}
#[inline(always)]
pub fn eventfd2(initval: u32, flags: i32) -> Result<usize, i32> {
    sys!(290, initval as usize, flags as usize)
}
#[inline(always)]
pub fn epoll_create1(flags: i32) -> Result<usize, i32> {
    sys!(291, flags as usize)
}
#[inline(always)]
pub fn dup3(oldfd: i32, newfd: i32, flags: i32) -> Result<usize, i32> {
    sys!(292, oldfd as usize, newfd as usize, flags as usize)
}
#[inline(always)]
pub fn pipe2(pipefd: *mut i32, flags: i32) -> Result<usize, i32> {
    sys!(293, pipefd as usize, flags as usize)
}
#[inline(always)]
pub fn inotify_init1(flags: i32) -> Result<usize, i32> {
    sys!(294, flags as usize)
}
#[inline(always)]
pub fn preadv(fd: i32, iov: *const u8, vlen: usize, pos: usize) -> Result<usize, i32> {
    sys!(295, fd as usize, iov as usize, vlen, pos)
}
#[inline(always)]
pub fn pwritev(fd: i32, iov: *const u8, vlen: usize, pos: usize) -> Result<usize, i32> {
    sys!(296, fd as usize, iov as usize, vlen, pos)
}
#[inline(always)]
pub fn rt_tgsigqueueinfo(tgid: i32, pid: i32, sig: i32, info: *const u8) -> Result<usize, i32> {
    sys!(
        297,
        tgid as usize,
        pid as usize,
        sig as usize,
        info as usize
    )
}
#[inline(always)]
pub fn perf_event_open(
    attr: *mut u8,
    pid: i32,
    cpu: i32,
    group_fd: i32,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        298,
        attr as usize,
        pid as usize,
        cpu as usize,
        group_fd as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn recvmmsg(
    sockfd: i32,
    msg: *mut u8,
    vlen: u32,
    flags: i32,
    timeout: *mut u8,
) -> Result<usize, i32> {
    sys!(
        299,
        sockfd as usize,
        msg as usize,
        vlen as usize,
        flags as usize,
        timeout as usize
    )
}
#[inline(always)]
pub fn fanotify_init(flags: u32, event_f_flags: u32) -> Result<usize, i32> {
    sys!(300, flags as usize, event_f_flags as usize)
}
#[inline(always)]
pub fn fanotify_mark(
    fanotify_fd: i32,
    flags: u32,
    mask: u64,
    dfd: i32,
    pathname: *const u8,
) -> Result<usize, i32> {
    sys!(
        301,
        fanotify_fd as usize,
        flags as usize,
        mask as usize,
        dfd as usize,
        pathname as usize
    )
}
#[inline(always)]
pub fn prlimit64(
    pid: i32,
    resource: u32,
    new_rlim: *const u8,
    old_rlim: *mut u8,
) -> Result<usize, i32> {
    sys!(
        302,
        pid as usize,
        resource as usize,
        new_rlim as usize,
        old_rlim as usize
    )
}
#[inline(always)]
pub fn name_to_handle_at(
    dfd: i32,
    name: *const u8,
    handle: *mut u8,
    mnt_id: *mut i32,
    flag: i32,
) -> Result<usize, i32> {
    sys!(
        303,
        dfd as usize,
        name as usize,
        handle as usize,
        mnt_id as usize,
        flag as usize
    )
}
#[inline(always)]
pub fn open_by_handle_at(mountdirfd: i32, handle: *mut u8, flags: i32) -> Result<usize, i32> {
    sys!(304, mountdirfd as usize, handle as usize, flags as usize)
}
#[inline(always)]
pub fn clock_adjtime(which_clock: i32, utx: *mut u8) -> Result<usize, i32> {
    sys!(305, which_clock as usize, utx as usize)
}
#[inline(always)]
pub fn syncfs(fd: i32) -> Result<usize, i32> {
    sys!(306, fd as usize)
}
#[inline(always)]
pub fn sendmmsg(fd: i32, mmsg: *mut u8, vlen: u32, flags: u32) -> Result<usize, i32> {
    sys!(
        307,
        fd as usize,
        mmsg as usize,
        vlen as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn setns(fd: i32, nstype: i32) -> Result<usize, i32> {
    sys!(308, fd as usize, nstype as usize)
}
#[inline(always)]
pub fn getcpu(cpup: *mut u32, nodep: *mut u32, unused: *mut u8) -> Result<usize, i32> {
    sys!(309, cpup as usize, nodep as usize, unused as usize)
}
#[inline(always)]
pub fn process_vm_readv(
    pid: i32,
    lvec: *const u8,
    liovcnt: usize,
    rvec: *const u8,
    riovcnt: usize,
    flags: usize,
) -> Result<usize, i32> {
    sys!(
        310,
        pid as usize,
        lvec as usize,
        liovcnt,
        rvec as usize,
        riovcnt,
        flags
    )
}
#[inline(always)]
pub fn process_vm_writev(
    pid: i32,
    lvec: *const u8,
    liovcnt: usize,
    rvec: *const u8,
    riovcnt: usize,
    flags: usize,
) -> Result<usize, i32> {
    sys!(
        311,
        pid as usize,
        lvec as usize,
        liovcnt,
        rvec as usize,
        riovcnt,
        flags
    )
}
#[inline(always)]
pub fn kcmp(pid1: i32, pid2: i32, type_: i32, idx1: usize, idx2: usize) -> Result<usize, i32> {
    sys!(
        312,
        pid1 as usize,
        pid2 as usize,
        type_ as usize,
        idx1,
        idx2
    )
}
#[inline(always)]
pub fn finit_module(fd: i32, uargs: *const u8, flags: i32) -> Result<usize, i32> {
    sys!(313, fd as usize, uargs as usize, flags as usize)
}
#[inline(always)]
pub fn sched_setattr(pid: i32, uattr: *mut u8, flags: u32) -> Result<usize, i32> {
    sys!(314, pid as usize, uattr as usize, flags as usize)
}
#[inline(always)]
pub fn sched_getattr(pid: i32, uattr: *mut u8, size: u32, flags: u32) -> Result<usize, i32> {
    sys!(
        315,
        pid as usize,
        uattr as usize,
        size as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn renameat2(
    olddfd: i32,
    oldname: *const u8,
    newdfd: i32,
    newname: *const u8,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        316,
        olddfd as usize,
        oldname as usize,
        newdfd as usize,
        newname as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn seccomp(op: u32, flags: u32, uargs: *const u8) -> Result<usize, i32> {
    sys!(317, op as usize, flags as usize, uargs as usize)
}
#[inline(always)]
pub fn getrandom(buf: *mut u8, count: usize, flags: u32) -> Result<usize, i32> {
    sys!(318, buf as usize, count, flags as usize)
}
#[inline(always)]
pub fn memfd_create(uname: *const u8, flags: u32) -> Result<usize, i32> {
    sys!(319, uname as usize, flags as usize)
}
#[inline(always)]
pub fn kexec_file_load(
    kernel_fd: i32,
    initrd_fd: i32,
    cmdline_len: usize,
    cmdline_ptr: *const u8,
    flags: usize,
) -> Result<usize, i32> {
    sys!(
        320,
        kernel_fd as usize,
        initrd_fd as usize,
        cmdline_len,
        cmdline_ptr as usize,
        flags
    )
}
#[inline(always)]
pub fn bpf(cmd: i32, attr: *mut u8, size: u32) -> Result<usize, i32> {
    sys!(321, cmd as usize, attr as usize, size as usize)
}
#[inline(always)]
pub fn execveat(
    fd: i32,
    filename: *const u8,
    argv: *const *const u8,
    envp: *const *const u8,
    flags: i32,
) -> Result<usize, i32> {
    sys!(
        322,
        fd as usize,
        filename as usize,
        argv as usize,
        envp as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn userfaultfd(flags: i32) -> Result<usize, i32> {
    sys!(323, flags as usize)
}
#[inline(always)]
pub fn membarrier(cmd: i32, flags: u32, cpu_id: i32) -> Result<usize, i32> {
    sys!(324, cmd as usize, flags as usize, cpu_id as usize)
}
#[inline(always)]
pub fn mlock2(start: usize, len: usize, flags: i32) -> Result<usize, i32> {
    sys!(325, start, len, flags as usize)
}
#[inline(always)]
pub fn copy_file_range(
    fd_in: i32,
    off_in: *mut usize,
    fd_out: i32,
    off_out: *mut usize,
    len: usize,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        326,
        fd_in as usize,
        off_in as usize,
        fd_out as usize,
        off_out as usize,
        len,
        flags as usize
    )
}
#[inline(always)]
pub fn preadv2(fd: i32, vec: *const u8, vlen: usize, pos: usize, flags: i32) -> Result<usize, i32> {
    sys!(327, fd as usize, vec as usize, vlen, pos, flags as usize)
}
#[inline(always)]
pub fn pwritev2(
    fd: i32,
    vec: *const u8,
    vlen: usize,
    pos: usize,
    flags: i32,
) -> Result<usize, i32> {
    sys!(328, fd as usize, vec as usize, vlen, pos, flags as usize)
}
#[inline(always)]
pub fn pkey_mprotect(start: usize, len: usize, prot: usize, pkey: i32) -> Result<usize, i32> {
    sys!(329, start, len, prot, pkey as usize)
}
#[inline(always)]
pub fn pkey_alloc(flags: usize, init_val: usize) -> Result<usize, i32> {
    sys!(330, flags, init_val)
}
#[inline(always)]
pub fn pkey_free(pkey: i32) -> Result<usize, i32> {
    sys!(331, pkey as usize)
}
#[inline(always)]
pub fn statx(
    dfd: i32,
    filename: *const u8,
    flags: u32,
    mask: u32,
    buffer: *mut u8,
) -> Result<usize, i32> {
    sys!(
        332,
        dfd as usize,
        filename as usize,
        flags as usize,
        mask as usize,
        buffer as usize
    )
}
#[inline(always)]
pub fn io_pgetevents(
    ctx_id: usize,
    min_nr: i64,
    nr: i64,
    events: *mut u8,
    timeout: *const u8,
    usig: *const u8,
) -> Result<usize, i32> {
    sys!(
        333,
        ctx_id,
        min_nr as usize,
        nr as usize,
        events as usize,
        timeout as usize,
        usig as usize
    )
}
#[inline(always)]
pub fn rseq(rseq: *mut u8, rseq_len: u32, flags: i32, sig: u32) -> Result<usize, i32> {
    sys!(
        334,
        rseq as usize,
        rseq_len as usize,
        flags as usize,
        sig as usize
    )
}
#[inline(always)]
pub fn pidfd_send_signal(pidfd: i32, sig: i32, info: *mut u8, flags: u32) -> Result<usize, i32> {
    sys!(
        424,
        pidfd as usize,
        sig as usize,
        info as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn io_uring_setup(entries: u32, p: *mut u8) -> Result<usize, i32> {
    sys!(425, entries as usize, p as usize)
}
#[inline(always)]
pub fn io_uring_enter(
    fd: i32,
    to_submit: u32,
    min_complete: u32,
    flags: u32,
    sig: *const u8,
) -> Result<usize, i32> {
    sys!(
        426,
        fd as usize,
        to_submit as usize,
        min_complete as usize,
        flags as usize,
        sig as usize
    )
}
#[inline(always)]
pub fn io_uring_register(fd: i32, opcode: u32, arg: *const u8, nr_args: u32) -> Result<usize, i32> {
    sys!(
        427,
        fd as usize,
        opcode as usize,
        arg as usize,
        nr_args as usize
    )
}
#[inline(always)]
pub fn open_tree(dfd: i32, filename: *const u8, flags: u32) -> Result<usize, i32> {
    sys!(428, dfd as usize, filename as usize, flags as usize)
}
#[inline(always)]
pub fn move_mount(
    from_dfd: i32,
    from_pathname: *const u8,
    to_dfd: i32,
    to_pathname: *const u8,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        429,
        from_dfd as usize,
        from_pathname as usize,
        to_dfd as usize,
        to_pathname as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn fsopen(fs_name: *const u8, flags: u32) -> Result<usize, i32> {
    sys!(430, fs_name as usize, flags as usize)
}
#[inline(always)]
pub fn fsconfig(
    fd: i32,
    cmd: u32,
    key: *const u8,
    value: *const u8,
    aux: i32,
) -> Result<usize, i32> {
    sys!(
        431,
        fd as usize,
        cmd as usize,
        key as usize,
        value as usize,
        aux as usize
    )
}
#[inline(always)]
pub fn fsmount(fs_fd: i32, flags: u32, attr_flags: u32) -> Result<usize, i32> {
    sys!(432, fs_fd as usize, flags as usize, attr_flags as usize)
}
#[inline(always)]
pub fn fspick(dfd: i32, path: *const u8, flags: u32) -> Result<usize, i32> {
    sys!(433, dfd as usize, path as usize, flags as usize)
}
#[inline(always)]
pub fn pidfd_open(pid: i32, flags: u32) -> Result<usize, i32> {
    sys!(434, pid as usize, flags as usize)
}
#[inline(always)]
pub fn clone3(uargs: *mut u8, size: usize) -> Result<usize, i32> {
    sys!(435, uargs as usize, size)
}
#[inline(always)]
pub fn close_range(fd: u32, max_fd: u32, flags: u32) -> Result<usize, i32> {
    sys!(436, fd as usize, max_fd as usize, flags as usize)
}
#[inline(always)]
pub fn openat2(dfd: i32, filename: *const u8, how: *mut u8, usize_: usize) -> Result<usize, i32> {
    sys!(437, dfd as usize, filename as usize, how as usize, usize_)
}
#[inline(always)]
pub fn pidfd_getfd(pidfd: i32, targetfd: i32, flags: u32) -> Result<usize, i32> {
    sys!(438, pidfd as usize, targetfd as usize, flags as usize)
}
#[inline(always)]
pub fn faccessat2(dfd: i32, filename: *const u8, mode: i32, flags: i32) -> Result<usize, i32> {
    sys!(
        439,
        dfd as usize,
        filename as usize,
        mode as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn process_madvise(
    pidfd: i32,
    vec: *const u8,
    vlen: usize,
    behavior: i32,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        440,
        pidfd as usize,
        vec as usize,
        vlen,
        behavior as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn epoll_pwait2(
    epfd: i32,
    events: *mut u8,
    maxevents: i32,
    timeout: *const u8,
    sigmask: *const u8,
    sigsetsize: usize,
) -> Result<usize, i32> {
    sys!(
        441,
        epfd as usize,
        events as usize,
        maxevents as usize,
        timeout as usize,
        sigmask as usize,
        sigsetsize
    )
}
#[inline(always)]
pub fn mount_setattr(
    dfd: i32,
    path: *const u8,
    flags: u32,
    uattr: *mut u8,
    usize_: usize,
) -> Result<usize, i32> {
    sys!(
        442,
        dfd as usize,
        path as usize,
        flags as usize,
        uattr as usize,
        usize_
    )
}
#[inline(always)]
pub fn quotactl_fd(fd: u32, cmd: u32, id: i32, addr: *mut u8) -> Result<usize, i32> {
    sys!(443, fd as usize, cmd as usize, id as usize, addr as usize)
}
#[inline(always)]
pub fn landlock_create_ruleset(attr: *const u8, size: usize, flags: u32) -> Result<usize, i32> {
    sys!(444, attr as usize, size, flags as usize)
}
#[inline(always)]
pub fn landlock_add_rule(
    ruleset_fd: i32,
    rule_type: i32,
    rule_attr: *const u8,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        445,
        ruleset_fd as usize,
        rule_type as usize,
        rule_attr as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn landlock_restrict_self(ruleset_fd: i32, flags: u32) -> Result<usize, i32> {
    sys!(446, ruleset_fd as usize, flags as usize)
}
#[inline(always)]
pub fn memfd_secret(flags: u32) -> Result<usize, i32> {
    sys!(447, flags as usize)
}
#[inline(always)]
pub fn process_mrelease(pidfd: i32, flags: u32) -> Result<usize, i32> {
    sys!(448, pidfd as usize, flags as usize)
}
#[inline(always)]
pub fn futex_waitv(
    waiters: *mut u8,
    nr_futexes: u32,
    flags: u32,
    timeout: *const u8,
    clockid: i32,
) -> Result<usize, i32> {
    sys!(
        449,
        waiters as usize,
        nr_futexes as usize,
        flags as usize,
        timeout as usize,
        clockid as usize
    )
}
#[inline(always)]
pub fn set_mempolicy_home_node(
    start: usize,
    len: usize,
    home_node: usize,
    flags: usize,
) -> Result<usize, i32> {
    sys!(450, start, len, home_node, flags)
}
#[inline(always)]
pub fn cachestat(fd: u32, cstat_range: *mut u8, cstat: *mut u8, flags: u32) -> Result<usize, i32> {
    sys!(
        451,
        fd as usize,
        cstat_range as usize,
        cstat as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn fchmodat2(dirfd: i32, filename: *const u8, mode: u32, flags: i32) -> Result<usize, i32> {
    sys!(
        452,
        dirfd as usize,
        filename as usize,
        mode as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn map_shadow_stack(addr: usize, size: usize, flags: u32) -> Result<usize, i32> {
    sys!(453, addr, size, flags as usize)
}
#[inline(always)]
pub fn futex_wake(uaddr: *mut u8, mask: usize, nr: i32, flags: u32) -> Result<usize, i32> {
    sys!(454, uaddr as usize, mask, nr as usize, flags as usize)
}
#[inline(always)]
pub fn futex_wait(
    uaddr: *mut u8,
    val: usize,
    mask: usize,
    flags: u32,
    timeout: *const u8,
    clockid: i32,
) -> Result<usize, i32> {
    sys!(
        455,
        uaddr as usize,
        val,
        mask,
        flags as usize,
        timeout as usize,
        clockid as usize
    )
}
#[inline(always)]
pub fn futex_requeue(
    waiters: *mut u8,
    flags: u32,
    nr_wake: i32,
    nr_requeue: i32,
) -> Result<usize, i32> {
    sys!(
        456,
        waiters as usize,
        flags as usize,
        nr_wake as usize,
        nr_requeue as usize
    )
}
#[inline(always)]
pub fn statmount(req: *const u8, buf: *mut u8, bufsize: usize, flags: u32) -> Result<usize, i32> {
    sys!(457, req as usize, buf as usize, bufsize, flags as usize)
}
#[inline(always)]
pub fn listmount(
    req: *const u8,
    mnt_ids: *mut u64,
    nr_mnt_ids: usize,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        458,
        req as usize,
        mnt_ids as usize,
        nr_mnt_ids,
        flags as usize
    )
}
#[inline(always)]
pub fn lsm_get_self_attr(
    attr: u32,
    ctx: *mut u8,
    size: *mut u32,
    flags: u32,
) -> Result<usize, i32> {
    sys!(
        459,
        attr as usize,
        ctx as usize,
        size as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn lsm_set_self_attr(attr: u32, ctx: *const u8, size: u32, flags: u32) -> Result<usize, i32> {
    sys!(
        460,
        attr as usize,
        ctx as usize,
        size as usize,
        flags as usize
    )
}
#[inline(always)]
pub fn lsm_list_modules(ids: *mut u64, size: *mut u32, flags: u32) -> Result<usize, i32> {
    sys!(461, ids as usize, size as usize, flags as usize)
}
#[inline(always)]
pub fn mseal(addr: usize, len: usize, flags: usize) -> Result<usize, i32> {
    sys!(462, addr, len, flags)
}
