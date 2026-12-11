use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use std::time::{Duration, Instant};

use kyaaa::trace::prelude::REPETITIONS;

use elf::Elf;
use ui::{Align, Rgb, icon};

const TARGET_TRIPLE: &str = "x86_64-unknown-none";
const CLOCK_MAX_SAMPLES: usize = 131_072;
const WARMUP_RUNS: usize = 64;
const CPU_ENV: &str = "KYAAA_CPU";
const HIST_BINS: usize = 44;
const BAR_WIDTH: usize = 24;

mod ui {
    use std::fmt::Write as _;
    use std::io::IsTerminal;
    use std::sync::OnceLock;

    pub type Rgb = (u8, u8, u8);

    pub const RULE_WIDTH: usize = 78;

    pub const FG: Rgb = (0xc0, 0xca, 0xf5);
    pub const FG_DARK: Rgb = (0xa9, 0xb1, 0xd6);
    pub const DARK5: Rgb = (0x73, 0x7a, 0xa2);
    pub const COMMENT: Rgb = (0x56, 0x5f, 0x89);
    pub const FAINT: Rgb = (0x47, 0x4e, 0x72);
    pub const GUTTER: Rgb = (0x3b, 0x42, 0x61);
    pub const BLUE: Rgb = (0x7a, 0xa2, 0xf7);
    pub const BLUE1: Rgb = (0x2a, 0xc3, 0xde);
    pub const CYAN: Rgb = (0x7d, 0xcf, 0xff);
    pub const MAGENTA: Rgb = (0xbb, 0x9a, 0xf7);
    pub const PURPLE: Rgb = (0x9d, 0x7c, 0xd8);
    pub const GREEN: Rgb = (0x9e, 0xce, 0x6a);
    pub const TEAL: Rgb = (0x73, 0xda, 0xca);
    pub const YELLOW: Rgb = (0xe0, 0xaf, 0x68);
    pub const ORANGE: Rgb = (0xff, 0x9e, 0x64);
    pub const RED: Rgb = (0xf7, 0x76, 0x8e);
    pub const PINK: Rgb = (0xff, 0x00, 0x7c);

    pub mod icon {
        pub const REPEAT: &str = "\u{f0456}";
        pub const CLOCK: &str = "\u{f0150}";
        pub const ARROW: &str = "\u{f054}";
        pub const OK: &str = "\u{f012c}";
        pub const ERR: &str = "\u{f0156}";
        pub const WARN: &str = "\u{f0026}";
        pub const CPU: &str = "\u{f4b5}";
        pub const CODE: &str = "\u{f121}";
        pub const FUNC: &str = "\u{f0e7}";
        pub const TAG: &str = "\u{f02b}";
        pub const DB: &str = "\u{f1c0}";
        pub const LAYERS: &str = "\u{f1b3}";
        pub const CHART: &str = "\u{f080}";
        pub const PLAY: &str = "\u{f04b}";
    }

    const RESET: &str = "\x1b[0m";
    const SPARK: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

    #[derive(Clone, Copy)]
    pub enum Align {
        Left,
        Right,
    }

    fn enabled() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| {
            if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
                return false;
            }
            if std::env::var_os("FORCE_COLOR")
                .is_some_and(|v| v.to_str() != Some("0") && !v.is_empty())
            {
                return true;
            }
            std::io::stdout().is_terminal()
        })
    }

    fn push_sgr(out: &mut String, color: Rgb, bold: bool) {
        let (r, g, b) = color;
        let weight = if bold { "1;" } else { "" };
        let _ = write!(out, "\x1b[{weight}38;2;{r};{g};{b}m");
    }

    fn mix(a: u8, b: u8, t: f64) -> u8 {
        (f64::from(a) + (f64::from(b) - f64::from(a)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    }

    pub fn lerp(a: Rgb, b: Rgb, t: f64) -> Rgb {
        (mix(a.0, b.0, t), mix(a.1, b.1, t), mix(a.2, b.2, t))
    }

    pub fn heat(ratio: f64) -> Rgb {
        let r = ratio.clamp(0.0, 1.0);
        if r < 0.5 {
            lerp(GREEN, YELLOW, r * 2.0)
        } else {
            lerp(YELLOW, RED, (r - 0.5) * 2.0)
        }
    }

    pub fn paint(text: &str, color: Rgb, bold: bool) -> String {
        if text.is_empty() || !enabled() {
            return text.to_owned();
        }
        let mut out = String::with_capacity(text.len() + 24);
        push_sgr(&mut out, color, bold);
        out.push_str(text);
        out.push_str(RESET);
        out
    }

    pub fn gradient(text: &str, from: Rgb, to: Rgb, bold: bool) -> String {
        if !enabled() {
            return text.to_owned();
        }
        let count = text.chars().count();
        let denom = count.saturating_sub(1).max(1) as f64;
        let mut out = String::with_capacity(text.len() * 16);
        for (i, ch) in text.chars().enumerate() {
            if ch == ' ' {
                out.push(' ');
                continue;
            }
            push_sgr(&mut out, lerp(from, to, i as f64 / denom), bold);
            out.push(ch);
        }
        if !out.is_empty() {
            out.push_str(RESET);
        }
        out
    }

    pub fn pad(text: &str, width: usize, align: Align) -> String {
        match align {
            Align::Left => format!("{text:<width$}"),
            Align::Right => format!("{text:>width$}"),
        }
    }

    pub fn cell(text: &str, width: usize, align: Align, color: Rgb, bold: bool) -> String {
        paint(&pad(text, width, align), color, bold)
    }

    pub fn gcell(text: &str, width: usize, align: Align, from: Rgb, to: Rgb, bold: bool) -> String {
        let fill = " ".repeat(width.saturating_sub(text.chars().count()));
        match align {
            Align::Left => format!("{}{fill}", gradient(text, from, to, bold)),
            Align::Right => format!("{fill}{}", gradient(text, from, to, bold)),
        }
    }

    pub fn truncate(text: &str, max: usize) -> String {
        if text.chars().count() <= max {
            return text.to_owned();
        }
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }

    pub fn group(number: &str) -> String {
        let (sign, digits) = number
            .strip_prefix('-')
            .map_or(("", number), |rest| ("-", rest));
        let len = digits.len();
        let mut out = String::with_capacity(len + len / 3 + 1);
        out.push_str(sign);
        for (i, ch) in digits.char_indices() {
            if i > 0 && (len - i).is_multiple_of(3) {
                out.push('_');
            }
            out.push(ch);
        }
        out
    }

    pub fn fixed(value: f64, decimals: usize) -> String {
        let text = format!("{value:.decimals$}");
        match text.split_once('.') {
            Some((int, frac)) => format!("{}.{frac}", group(int)),
            None => group(&text),
        }
    }

    pub fn size(bytes: u64) -> String {
        let value = bytes as f64;
        if bytes >= 1 << 20 {
            format!("{:.2} MB", value / 1_048_576.0)
        } else if bytes >= 1 << 10 {
            format!("{:.2} KB", value / 1024.0)
        } else {
            format!("{bytes} B")
        }
    }

    pub fn heading(glyph: &str, title: &str, meta: &str, accent: (Rgb, Rgb)) -> String {
        let meta_len = meta.chars().count();
        let tail = if meta_len == 0 { 0 } else { meta_len + 1 };
        let title = truncate(title, RULE_WIDTH.saturating_sub(7 + tail));
        let fill = RULE_WIDTH
            .saturating_sub(5 + title.chars().count() + tail)
            .max(2);
        let mut line = format!(
            "  {} {} {}",
            gradient(glyph, accent.0, accent.1, true),
            gradient(&title, accent.0, accent.1, true),
            gradient(&"─".repeat(fill), accent.1, GUTTER, false),
        );
        if meta_len > 0 {
            line.push(' ');
            line.push_str(&paint(meta, DARK5, false));
        }
        line
    }

    pub fn rule() -> String {
        format!("  {}", paint(&"─".repeat(RULE_WIDTH - 2), GUTTER, false))
    }

    pub fn dot(color: Rgb) -> String {
        paint("●", color, false)
    }

    pub fn bar(ratio: f64, width: usize, from: Rgb, to: Rgb) -> String {
        let ratio = if ratio.is_finite() {
            ratio.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mut units = (ratio * (width * 2) as f64).round() as usize;
        if units == 0 && ratio > 0.0 {
            units = 1;
        }
        let full = units / 2;
        let half = units % 2;
        let rest = width.saturating_sub(full + half);
        let mut filled = "━".repeat(full);
        if half == 1 {
            filled.push('╸');
        }
        format!(
            "{}{}",
            gradient(&filled, from, lerp(from, to, ratio), false),
            paint(&"─".repeat(rest), GUTTER, false),
        )
    }

    pub fn stacked(parts: &[(u64, Rgb)], width: usize) -> String {
        let total: u64 = parts.iter().map(|p| p.0).sum();
        if total == 0 {
            return paint(&"─".repeat(width), GUTTER, false);
        }
        let mut cells: Vec<usize> = parts
            .iter()
            .map(|&(size, _)| {
                if size == 0 {
                    0
                } else {
                    ((size as f64 / total as f64) * width as f64)
                        .round()
                        .max(1.0) as usize
                }
            })
            .collect();
        let used: usize = cells.iter().sum();
        let widest = cells
            .iter()
            .enumerate()
            .max_by_key(|&(_, &c)| c)
            .map(|(i, _)| i);
        if let Some(i) = widest {
            if used > width {
                cells[i] = cells[i].saturating_sub(used - width);
            } else {
                cells[i] += width - used;
            }
        }
        parts
            .iter()
            .zip(&cells)
            .map(|(&(_, color), &n)| paint(&"━".repeat(n), color, false))
            .collect()
    }

    pub fn sparkline(values: &[u64], from: Rgb, to: Rgb) -> String {
        let max = values.iter().copied().max().unwrap_or(0);
        let mut out = String::new();
        for &v in values {
            if v == 0 || max == 0 {
                out.push_str(&paint("▁", GUTTER, false));
                continue;
            }
            let t = v as f64 / max as f64;
            let level = ((t * 7.0).round() as usize).min(7);
            out.push_str(&paint(&SPARK[level].to_string(), lerp(from, to, t), false));
        }
        out
    }

    fn status(glyph: &str, color: Rgb, message: &str, message_color: Rgb) -> String {
        format!(
            "  {} {}",
            paint(glyph, color, true),
            paint(message, message_color, false)
        )
    }

    pub fn ok(message: &str) -> String {
        status(icon::OK, GREEN, message, FG)
    }

    pub fn warn(message: &str) -> String {
        status(icon::WARN, YELLOW, message, FG)
    }

    pub fn err(message: &str) -> String {
        status(icon::ERR, RED, message, RED)
    }

    pub fn step(index: usize, total: usize, name: &str) -> String {
        format!(
            "  {} {} {}",
            paint(icon::ARROW, CYAN, true),
            paint(&format!("[{index}/{total}]"), COMMENT, false),
            gradient(name, BLUE, CYAN, true),
        )
    }
}

mod sys {
    use std::arch::asm;

    const SYS_MMAP: usize = 9;
    const SYS_MUNMAP: usize = 11;
    const SYS_FORK: usize = 57;
    const SYS_WAIT4: usize = 61;
    const SYS_SCHED_SETAFFINITY: usize = 203;
    const SYS_SCHED_GETAFFINITY: usize = 204;
    const SYS_GETCPU: usize = 309;

    const PROT_READ: usize = 0x1;
    const PROT_WRITE: usize = 0x2;
    const PROT_EXEC: usize = 0x4;
    const MAP_SHARED: usize = 0x01;
    const MAP_ANONYMOUS: usize = 0x20;
    const MAP_FIXED_NOREPLACE: usize = 0x10_0000;
    const EEXIST: isize = 17;

    pub const CPU_SET_WORDS: usize = 128;
    pub type CpuMask = [u64; CPU_SET_WORDS];

    unsafe fn syscall(nr: usize, args: [usize; 6]) -> isize {
        let ret: isize;
        unsafe {
            asm!(
                "syscall",
                inlateout("rax") nr => ret,
                in("rdi") args[0],
                in("rsi") args[1],
                in("rdx") args[2],
                in("r10") args[3],
                in("r8") args[4],
                in("r9") args[5],
                lateout("rcx") _,
                lateout("r11") _,
                options(nostack)
            );
        }
        ret
    }

    pub unsafe fn fork() -> isize {
        unsafe { syscall(SYS_FORK, [0; 6]) }
    }

    pub unsafe fn wait4(pid: isize) -> isize {
        unsafe { syscall(SYS_WAIT4, [pid as usize, 0, 0, 0, 0, 0]) }
    }

    pub unsafe fn getcpu() -> usize {
        let mut cpu = 0u32;
        unsafe {
            syscall(SYS_GETCPU, [ptr_addr(&raw mut cpu), 0, 0, 0, 0, 0]);
        }
        cpu as usize
    }

    fn ptr_addr(p: *mut u32) -> usize {
        p as usize
    }

    unsafe fn sched_getaffinity(mask: &mut CpuMask) -> isize {
        unsafe {
            syscall(
                SYS_SCHED_GETAFFINITY,
                [0, size_of::<CpuMask>(), mask.as_mut_ptr() as usize, 0, 0, 0],
            )
        }
    }

    unsafe fn sched_setaffinity(mask: &CpuMask) -> isize {
        unsafe {
            syscall(
                SYS_SCHED_SETAFFINITY,
                [0, size_of::<CpuMask>(), mask.as_ptr() as usize, 0, 0, 0],
            )
        }
    }

    pub struct CpuPin {
        saved: CpuMask,
    }

    impl CpuPin {
        pub fn engage(cpu: usize) -> Result<Self, String> {
            if cpu >= CPU_SET_WORDS * 64 {
                return Err(format!("cpu {cpu} is out of range"));
            }

            let mut saved = [0u64; CPU_SET_WORDS];
            let got = unsafe { sched_getaffinity(&mut saved) };
            if got < 0 {
                return Err(format!("sched_getaffinity failed: errno {}", -got));
            }

            let mut mask = [0u64; CPU_SET_WORDS];
            mask[cpu / 64] = 1u64 << (cpu % 64);
            let set = unsafe { sched_setaffinity(&mask) };
            if set < 0 {
                return Err(format!(
                    "sched_setaffinity(cpu {cpu}) failed: errno {}",
                    -set
                ));
            }

            Ok(Self { saved })
        }
    }

    impl Drop for CpuPin {
        fn drop(&mut self) {
            let _ = unsafe { sched_setaffinity(&self.saved) };
        }
    }

    pub struct Mapping {
        ptr: *mut u8,
        len: usize,
    }

    impl Mapping {
        pub fn fixed(addr: usize, len: usize) -> Result<Self, isize> {
            let ret = unsafe {
                syscall(
                    SYS_MMAP,
                    [
                        addr,
                        len,
                        PROT_READ | PROT_WRITE | PROT_EXEC,
                        MAP_SHARED | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE,
                        usize::MAX,
                        0,
                    ],
                )
            };
            if (-4095..0).contains(&ret) {
                return Err(-ret);
            }
            let map = Self {
                ptr: ret as *mut u8,
                len,
            };
            if map.ptr as usize != addr {
                return Err(EEXIST);
            }
            Ok(map)
        }

        pub fn ptr(&self) -> *mut u8 {
            self.ptr
        }
    }

    impl Drop for Mapping {
        fn drop(&mut self) {
            let _ = unsafe { syscall(SYS_MUNMAP, [self.ptr as usize, self.len, 0, 0, 0, 0]) };
        }
    }
}

mod elf {
    pub struct Section {
        pub name: String,
        pub kind: u32,
        pub vaddr: u64,
        pub offset: u64,
        pub size: u64,
        pub link: usize,
        pub entsize: u64,
    }

    pub struct Segment {
        pub vaddr: u64,
        pub memsz: u64,
        pub offset: u64,
        pub filesz: u64,
    }

    pub struct Elf<'a> {
        bytes: &'a [u8],
        pub entry: u64,
        phoff: usize,
        phentsize: usize,
        phnum: usize,
        shoff: usize,
        shentsize: usize,
        shnum: usize,
        shstrndx: usize,
    }

    fn read<const N: usize>(bytes: &[u8], off: usize) -> Result<[u8; N], String> {
        off.checked_add(N)
            .and_then(|end| bytes.get(off..end))
            .and_then(|slice| slice.try_into().ok())
            .ok_or_else(|| format!("unexpected EOF in ELF at offset {off:#x}"))
    }

    fn u16_at(bytes: &[u8], off: usize) -> Result<u16, String> {
        read::<2>(bytes, off).map(u16::from_le_bytes)
    }

    fn u32_at(bytes: &[u8], off: usize) -> Result<u32, String> {
        read::<4>(bytes, off).map(u32::from_le_bytes)
    }

    fn u64_at(bytes: &[u8], off: usize) -> Result<u64, String> {
        read::<8>(bytes, off).map(u64::from_le_bytes)
    }

    fn cstr(table: &[u8], off: usize) -> Option<&str> {
        let rest = table.get(off..)?;
        let nul = rest.iter().position(|&b| b == 0)?;
        std::str::from_utf8(&rest[..nul]).ok()
    }

    pub fn find<'s>(sections: &'s [Section], name: &str) -> Option<&'s Section> {
        sections.iter().find(|s| s.name == name)
    }

    impl<'a> Elf<'a> {
        pub fn parse(bytes: &'a [u8]) -> Result<Self, String> {
            if bytes.len() < 64 || !bytes.starts_with(b"\x7fELF") || bytes[4] != 2 || bytes[5] != 1
            {
                return Err("invalid ELF64 little-endian header".to_owned());
            }
            Ok(Self {
                bytes,
                entry: u64_at(bytes, 24)?,
                phoff: u64_at(bytes, 32)? as usize,
                shoff: u64_at(bytes, 40)? as usize,
                phentsize: usize::from(u16_at(bytes, 54)?),
                phnum: usize::from(u16_at(bytes, 56)?),
                shentsize: usize::from(u16_at(bytes, 58)?),
                shnum: usize::from(u16_at(bytes, 60)?),
                shstrndx: usize::from(u16_at(bytes, 62)?),
            })
        }

        fn slice(&self, off: u64, len: u64) -> Result<&'a [u8], String> {
            let start = off as usize;
            let end = start
                .checked_add(len as usize)
                .ok_or_else(|| "ELF range overflow".to_owned())?;
            self.bytes
                .get(start..end)
                .ok_or_else(|| format!("ELF range {start:#x}..{end:#x} is outside the file"))
        }

        pub fn segments(&self) -> Result<Vec<Segment>, String> {
            let mut out = Vec::with_capacity(self.phnum);
            for i in 0..self.phnum {
                let p = self.phoff + i * self.phentsize;
                if u32_at(self.bytes, p)? == 1 {
                    out.push(Segment {
                        offset: u64_at(self.bytes, p + 8)?,
                        vaddr: u64_at(self.bytes, p + 16)?,
                        filesz: u64_at(self.bytes, p + 32)?,
                        memsz: u64_at(self.bytes, p + 40)?,
                    });
                }
            }
            Ok(out)
        }

        fn read_section(&self, index: usize, names: &[u8]) -> Result<Section, String> {
            let s = self.shoff + index * self.shentsize;
            let name_off = u32_at(self.bytes, s)? as usize;
            Ok(Section {
                name: cstr(names, name_off).unwrap_or_default().to_owned(),
                kind: u32_at(self.bytes, s + 4)?,
                vaddr: u64_at(self.bytes, s + 16)?,
                offset: u64_at(self.bytes, s + 24)?,
                size: u64_at(self.bytes, s + 32)?,
                link: u32_at(self.bytes, s + 40)? as usize,
                entsize: u64_at(self.bytes, s + 56)?,
            })
        }

        pub fn sections(&self) -> Result<Vec<Section>, String> {
            if self.shoff == 0 || self.shnum == 0 || self.shstrndx >= self.shnum {
                return Err("ELF missing section headers or shstrtab".to_owned());
            }
            let shstr = self.read_section(self.shstrndx, &[])?;
            let names = self.slice(shstr.offset, shstr.size)?;
            (0..self.shnum)
                .map(|i| self.read_section(i, names))
                .collect()
        }

        pub fn symbols(&self, sections: &[Section]) -> Result<Vec<(String, u64)>, String> {
            let symtab = find(sections, ".symtab").ok_or("no .symtab section found")?;
            let strtab_sec = sections.get(symtab.link).ok_or("invalid .strtab link")?;
            let strtab = self.slice(strtab_sec.offset, strtab_sec.size)?;
            if symtab.entsize == 0 {
                return Ok(Vec::new());
            }
            let mut out = Vec::new();
            for i in 0..symtab.size / symtab.entsize {
                let entry = (symtab.offset + i * symtab.entsize) as usize;
                let st_size = u64_at(self.bytes, entry + 16)?;
                if st_size == 0 {
                    continue;
                }
                let st_name = u32_at(self.bytes, entry)? as usize;
                if let Some(name) = cstr(strtab, st_name)
                    && !name.is_empty()
                {
                    out.push((name.to_owned(), st_size));
                }
            }
            Ok(out)
        }
    }
}

mod asm {
    use std::collections::HashMap;
    use std::fmt::Write as _;
    use std::path::Path;
    use std::process::Command;

    use super::ui::{self, Align, Rgb, icon};

    pub struct Inst {
        pub addr: u64,
        pub bytes: String,
        pub size: usize,
        pub prefix: String,
        pub mnemonic: String,
        pub operands: String,
    }

    pub struct Function {
        pub name: String,
        pub addr: u64,
        pub insts: Vec<Inst>,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Kind {
        Call,
        Ret,
        Branch,
        Stack,
        Arith,
        Logic,
        Move,
        CMove,
        Compare,
        Simd,
        Timing,
        System,
        Nop,
        Other,
    }

    impl Kind {
        pub fn of(m: &str) -> Self {
            match m {
                "call" | "callq" => Self::Call,
                "ret" | "retq" | "retf" | "iret" | "iretd" | "iretq" | "sysret" | "sysretq" => {
                    Self::Ret
                }
                "jmp" | "jmpq" | "loop" | "loope" | "loopne" => Self::Branch,
                "push" | "pushq" | "pop" | "popq" | "pushf" | "pushfq" | "popf" | "popfq"
                | "enter" | "leave" | "leaveq" => Self::Stack,
                "add" | "sub" | "mul" | "div" | "imul" | "idiv" | "inc" | "dec" | "neg" | "adc"
                | "sbb" | "adcx" | "adox" | "mulx" | "cbw" | "cwde" | "cdqe" | "cwd" | "cdq"
                | "cqo" => Self::Arith,
                "and" | "or" | "xor" | "not" | "shl" | "shr" | "sal" | "sar" | "rol" | "ror"
                | "rcl" | "rcr" | "shld" | "shrd" | "andn" | "bt" | "bts" | "btr" | "btc"
                | "bsf" | "bsr" | "lzcnt" | "tzcnt" | "popcnt" | "bswap" | "rorx" | "sarx"
                | "shlx" | "shrx" | "bextr" | "bzhi" | "blsi" | "blsr" | "blsmsk" | "pdep"
                | "pext" => Self::Logic,
                "cmp" | "test" => Self::Compare,
                "lea" | "xchg" | "cmpxchg" | "xadd" => Self::Move,
                "rdtsc" | "rdtscp" | "lfence" | "mfence" | "sfence" | "cpuid" | "pause"
                | "serialize" | "rdpmc" | "clflush" | "clflushopt" | "clwb" => Self::Timing,
                "syscall" | "sysenter" | "sysexit" | "int" | "hlt" | "ud2" | "ud1" | "wrmsr"
                | "rdmsr" | "cli" | "sti" | "invd" | "wbinvd" | "swapgs" | "lgdt" | "lidt" => {
                    Self::System
                }
                "nop" | "int3" | "endbr64" | "endbr32" | "fnop" => Self::Nop,
                _ => Self::guess(m),
            }
        }

        fn guess(m: &str) -> Self {
            if m.starts_with('j') {
                Self::Branch
            } else if m.starts_with("cmov") || m.starts_with("set") {
                Self::CMove
            } else if m.starts_with("prefetch") {
                Self::Timing
            } else if Self::is_simd(m) {
                Self::Simd
            } else if m.starts_with("mov") {
                Self::Move
            } else if m.starts_with("nop") {
                Self::Nop
            } else {
                Self::Other
            }
        }

        fn is_simd(m: &str) -> bool {
            const PREFIXES: [&str; 23] = [
                "movdq", "padd", "psub", "pxor", "por", "pand", "pcmp", "pshuf", "pmul", "pmov",
                "punpck", "pack", "pins", "pext", "pblend", "palign", "pmin", "pmax", "pabs",
                "psll", "psrl", "psra", "ptest",
            ];
            (m.starts_with('v') && m.len() > 2)
                || m.ends_with("ps")
                || m.ends_with("pd")
                || m.ends_with("ss")
                || m.ends_with("sd")
                || PREFIXES.iter().any(|p| m.starts_with(p))
        }

        pub fn palette(self) -> (Rgb, Rgb) {
            match self {
                Self::Call => (ui::ORANGE, ui::PINK),
                Self::Ret => (ui::RED, ui::ORANGE),
                Self::Branch => (ui::PINK, ui::MAGENTA),
                Self::Stack => (ui::MAGENTA, ui::PURPLE),
                Self::Arith => (ui::BLUE, ui::CYAN),
                Self::Logic => (ui::CYAN, ui::TEAL),
                Self::Move => (ui::GREEN, ui::TEAL),
                Self::CMove => (ui::GREEN, ui::YELLOW),
                Self::Compare => (ui::YELLOW, ui::ORANGE),
                Self::Simd => (ui::BLUE1, ui::PURPLE),
                Self::Timing => (ui::YELLOW, ui::PINK),
                Self::System => (ui::RED, ui::YELLOW),
                Self::Nop => (ui::COMMENT, ui::GUTTER),
                Self::Other => (ui::FG, ui::FG_DARK),
            }
        }

        pub fn marker(self) -> &'static str {
            match self {
                Self::Call => "→",
                Self::Ret => "←",
                Self::Branch => "↳",
                Self::Timing => "◆",
                Self::System => "✦",
                _ => " ",
            }
        }
    }

    fn take_word(s: &str) -> Option<(&str, &str)> {
        if s.is_empty() {
            return None;
        }
        let (word, rest) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
        Some((word, rest.trim_start()))
    }

    fn split_asm(asm: &str) -> (&str, &str, &str) {
        const PREFIXES: &[&str] = &[
            "lock", "rep", "repz", "repnz", "repe", "repne", "bnd", "notrack", "data16", "addr32",
            "cs", "ds", "es", "fs", "gs", "ss", "xacquire", "xrelease",
        ];
        let asm = asm.trim();
        let mut rest = asm;
        let mut consumed = 0;
        loop {
            let (word, tail) = take_word(rest).unwrap_or((rest, ""));
            if PREFIXES.contains(&word) && !tail.is_empty() {
                consumed = asm.len() - tail.len();
                rest = tail;
            } else {
                return (asm[..consumed].trim_end(), word, tail);
            }
        }
    }

    fn parse_header(line: &str) -> Option<(u64, String)> {
        if line.starts_with(char::is_whitespace) {
            return None;
        }
        let (addr, rest) = line.split_once(" <")?;
        let name = rest.strip_suffix(">:")?;
        Some((u64::from_str_radix(addr, 16).ok()?, name.to_owned()))
    }

    fn parse_inst(line: &str) -> Option<Inst> {
        let (addr, rest) = line.split_once(':')?;
        let addr = u64::from_str_radix(addr.trim(), 16).ok()?;
        let mut tail = rest.trim_start();
        let mut bytes: Vec<&str> = Vec::new();
        while let Some((word, after)) = take_word(tail) {
            if word.len() == 2 && word.bytes().all(|b| b.is_ascii_hexdigit()) {
                bytes.push(word);
                tail = after;
            } else {
                break;
            }
        }
        if tail.is_empty() {
            return None;
        }
        let asm = tail.replace('\t', " ");
        let (prefix, mnemonic, operands) = split_asm(&asm);
        Some(Inst {
            addr,
            size: bytes.len(),
            bytes: bytes.join(" "),
            prefix: prefix.to_owned(),
            mnemonic: mnemonic.to_owned(),
            operands: operands.trim().to_owned(),
        })
    }

    fn parse(text: &str) -> Vec<Function> {
        let mut funcs: Vec<Function> = Vec::new();
        for line in text.lines() {
            if let Some((addr, name)) = parse_header(line) {
                funcs.push(Function {
                    name,
                    addr,
                    insts: Vec::new(),
                });
            } else if let Some(inst) = parse_inst(line)
                && let Some(current) = funcs.last_mut()
            {
                current.insts.push(inst);
            }
        }
        funcs
    }

    pub fn disassemble(bin: &Path) -> Result<Vec<Function>, String> {
        let attempts: [(&str, &[&str]); 2] = [
            ("objdump", &["-d", "-C", "-w", "-M", "intel"]),
            ("llvm-objdump", &["-d", "-C", "--x86-asm-syntax=intel"]),
        ];
        let mut errors = Vec::new();
        for (tool, args) in attempts {
            match Command::new(tool).args(args).arg(bin).output() {
                Ok(out) if out.status.success() => {
                    return Ok(parse(&String::from_utf8_lossy(&out.stdout)));
                }
                Ok(out) => errors.push(format!(
                    "`{tool}` failed: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                )),
                Err(e) => errors.push(format!("`{tool}` unavailable: {e}")),
            }
        }
        Err(errors.join("; "))
    }

    pub fn mix(funcs: &[Function]) -> (usize, Vec<(String, usize)>) {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        let mut total = 0;
        for inst in funcs.iter().flat_map(|f| &f.insts) {
            *counts.entry(inst.mnemonic.as_str()).or_default() += 1;
            total += 1;
        }
        let mut rows: Vec<(String, usize)> = counts
            .into_iter()
            .map(|(name, n)| (name.to_owned(), n))
            .collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        (total, rows)
    }

    fn is_gpr(w: &str) -> bool {
        matches!(
            w,
            "rax"
                | "rbx"
                | "rcx"
                | "rdx"
                | "rsi"
                | "rdi"
                | "eax"
                | "ebx"
                | "ecx"
                | "edx"
                | "esi"
                | "edi"
                | "ax"
                | "bx"
                | "cx"
                | "dx"
                | "si"
                | "di"
                | "al"
                | "bl"
                | "cl"
                | "dl"
                | "ah"
                | "bh"
                | "ch"
                | "dh"
                | "sil"
                | "dil"
        ) || w.strip_prefix('r').is_some_and(|d| {
            d.trim_end_matches(['d', 'w', 'b'])
                .parse::<u8>()
                .is_ok_and(|n| (8..=15).contains(&n))
        })
    }

    fn is_vector(w: &str) -> bool {
        ["xmm", "ymm", "zmm"].iter().any(|p| {
            w.strip_prefix(p)
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
    }

    fn register(w: &str) -> Option<Rgb> {
        match w {
            "rsp" | "esp" | "sp" | "spl" | "rbp" | "ebp" | "bp" | "bpl" => Some(ui::PURPLE),
            "rip" | "eip" => Some(ui::YELLOW),
            "cs" | "ds" | "es" | "fs" | "gs" | "ss" => Some(ui::ORANGE),
            _ if is_gpr(w) => Some(ui::BLUE),
            _ if is_vector(w) => Some(ui::BLUE1),
            _ => None,
        }
    }

    fn word_style(word: &str, target: bool) -> Option<(Rgb, bool)> {
        if matches!(
            word,
            "BYTE"
                | "WORD"
                | "DWORD"
                | "QWORD"
                | "TBYTE"
                | "OWORD"
                | "FWORD"
                | "XMMWORD"
                | "YMMWORD"
                | "ZMMWORD"
                | "PTR"
        ) {
            return Some((ui::COMMENT, false));
        }
        if let Some(color) = register(word) {
            return Some((color, false));
        }
        if target && word.len() >= 3 && word.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some((ui::RED, true));
        }
        None
    }

    fn scan(chars: &[char], from: usize, keep: impl Fn(char) -> bool) -> usize {
        chars[from..]
            .iter()
            .position(|&c| !keep(c))
            .map_or(chars.len(), |p| from + p)
    }

    fn highlight(ops: &str, branch: bool) -> String {
        let (code, note) = ops
            .split_once('#')
            .map_or((ops, ""), |(c, n)| (c.trim_end(), n.trim()));
        let chars: Vec<char> = code.chars().collect();
        let mut out = String::with_capacity(code.len() * 12);
        let mut in_mem = false;
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            let end = if c.is_ascii_alphabetic() || matches!(c, '_' | '$' | '.') {
                scan(&chars, i, |x| {
                    x.is_ascii_alphanumeric() || matches!(x, '_' | '.' | '$' | '@')
                })
            } else if c.is_ascii_digit() {
                scan(&chars, i, |x| x.is_ascii_alphanumeric())
            } else if c == '<' {
                chars[i..]
                    .iter()
                    .position(|&x| x == '>')
                    .map_or(i + 1, |p| i + p + 1)
            } else {
                i + 1
            };
            let token: String = chars[i..end].iter().collect();
            let target = branch && !in_mem;
            let style = match c {
                '[' => {
                    in_mem = true;
                    Some((ui::MAGENTA, true))
                }
                ']' => {
                    in_mem = false;
                    Some((ui::MAGENTA, true))
                }
                ',' => Some((ui::COMMENT, false)),
                '+' | '-' | '*' | ':' => Some((ui::DARK5, false)),
                '<' => Some((ui::GREEN, false)),
                _ if c.is_ascii_digit() => {
                    Some((if target { ui::RED } else { ui::ORANGE }, target))
                }
                _ if c.is_ascii_alphabetic() || matches!(c, '_' | '$' | '.') => {
                    word_style(&token, target)
                }
                _ => None,
            };
            match style {
                Some((color, bold)) => out.push_str(&ui::paint(&token, color, bold)),
                None => out.push_str(&token),
            }
            if c == ',' && chars.get(end) != Some(&' ') {
                out.push(' ');
            }
            i = end;
        }
        if !note.is_empty() {
            out.push_str("  ");
            out.push_str(&ui::paint(&format!("# {note}"), ui::COMMENT, false));
        }
        out
    }

    fn render_inst(out: &mut String, inst: &Inst) {
        let kind = Kind::of(&inst.mnemonic);
        let (from, to) = kind.palette();
        let shown = if inst.size > 8 {
            let head: Vec<&str> = inst.bytes.split(' ').take(7).collect();
            format!("{} …", head.join(" "))
        } else {
            inst.bytes.clone()
        };

        let mut head = String::new();
        let mut plain = inst.mnemonic.chars().count();
        if !inst.prefix.is_empty() {
            head.push_str(&ui::paint(&inst.prefix, ui::COMMENT, false));
            head.push(' ');
            plain += inst.prefix.chars().count() + 1;
        }
        head.push_str(&ui::gradient(&inst.mnemonic, from, to, kind != Kind::Nop));
        let gap = " ".repeat(10usize.saturating_sub(plain).max(1));

        let _ = writeln!(
            out,
            "  {} {}  {} {} {head}{gap}{}",
            ui::paint(kind.marker(), from, true),
            ui::cell(
                &format!("{:x}", inst.addr),
                8,
                Align::Right,
                ui::COMMENT,
                false
            ),
            ui::cell(&shown, 23, Align::Left, ui::FAINT, false),
            ui::paint("│", ui::GUTTER, false),
            highlight(&inst.operands, matches!(kind, Kind::Call | Kind::Branch)),
        );
    }

    fn render_function(out: &mut String, f: &Function) {
        let size: usize = f.insts.iter().map(|i| i.size).sum();
        let meta = format!(
            "0x{:08x} · {} insts · {}",
            f.addr,
            f.insts.len(),
            ui::size(size as u64)
        );
        let _ = writeln!(
            out,
            "{}",
            ui::heading(icon::FUNC, &f.name, &meta, (ui::BLUE, ui::CYAN))
        );
        for inst in &f.insts {
            render_inst(out, inst);
        }
        out.push('\n');
    }

    pub fn render(funcs: &[Function], name: &str) -> String {
        let insts: usize = funcs.iter().map(|f| f.insts.len()).sum();
        let bytes: usize = funcs.iter().flat_map(|f| &f.insts).map(|i| i.size).sum();
        let meta = format!(
            "{name} · {} fns · {insts} insts · {}",
            funcs.len(),
            ui::size(bytes as u64)
        );

        let legend = [
            ("call", Kind::Call),
            ("ret", Kind::Ret),
            ("jmp", Kind::Branch),
            ("push", Kind::Stack),
            ("add", Kind::Arith),
            ("xor", Kind::Logic),
            ("mov", Kind::Move),
            ("cmovz", Kind::CMove),
            ("cmp", Kind::Compare),
            ("vaddps", Kind::Simd),
            ("rdtsc", Kind::Timing),
            ("syscall", Kind::System),
            ("nop", Kind::Nop),
        ]
        .map(|(text, kind)| {
            let (from, to) = kind.palette();
            ui::gradient(text, from, to, kind != Kind::Nop)
        })
        .join("  ");

        let mut out = String::new();
        let _ = writeln!(
            out,
            "{}\n\n  {legend}\n",
            ui::heading(icon::CODE, "DISASSEMBLY", &meta, (ui::MAGENTA, ui::BLUE))
        );
        for f in funcs {
            render_function(&mut out, f);
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct ClockReading {
    pub ghz: Option<f64>,
    pub cycles: Option<f64>,
    pub ns: Option<f64>,
}

pub struct ExampleRunConfig<'a> {
    pub action: &'a str,
    pub cargo_subcommand: &'a str,
    pub extra_args: &'a [&'a str],
    pub features: &'a [&'a str],
    pub parse_clock: bool,
    pub runs: usize,
}

struct CpuProfile {
    idx: usize,
    online: bool,
    cur_khz: Option<u64>,
    min_khz: Option<u64>,
    max_khz: Option<u64>,
    governor: Option<String>,
    usage_pct: Option<f64>,
}

struct SummaryRow {
    label: &'static str,
    cycles: f64,
    ns: Option<f64>,
    from: Rgb,
    to: Rgb,
}

pub struct Task;

impl Task {
    fn pick_cpu() -> usize {
        std::env::var(CPU_ENV)
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or_else(|| unsafe { sys::getcpu() })
    }

    fn read_cpu_ghz(cpu: usize) -> Option<f64> {
        fs::read_to_string(format!(
            "/sys/devices/system/cpu/cpu{cpu}/cpufreq/scaling_cur_freq"
        ))
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()
        .map(|khz| khz as f64 / 1_000_000.0)
    }

    fn fork_and_wait(entry: extern "C" fn() -> !) -> Result<(), String> {
        match unsafe { sys::fork() } {
            0 => entry(),
            pid if pid > 0 => {
                unsafe { sys::wait4(pid) };
                Ok(())
            }
            err => Err(format!("fork() failed: errno {}", -err)),
        }
    }

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask must be inside the workspace root")
            .to_path_buf()
    }

    fn example_binary_path(root: &Path, file_name: &str) -> PathBuf {
        root.join("target")
            .join(TARGET_TRIPLE)
            .join("release")
            .join("examples")
            .join(file_name)
    }

    fn discover_examples() -> Result<Vec<String>, String> {
        let dir = Self::workspace_root().join("examples");
        let mut names: Vec<String> = fs::read_dir(&dir)
            .map_err(|e| format!("failed to read `{}`: {e}", dir.display()))?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "rs"))
            .filter_map(|path| path.file_stem()?.to_str().map(ToOwned::to_owned))
            .collect();
        names.sort();
        Ok(names)
    }

    fn read_tsc_hz() -> f64 {
        let window = Duration::from_millis(10);
        let t0 = Instant::now();
        let c0 = unsafe { core::arch::x86_64::_rdtsc() };
        while t0.elapsed() < window {
            core::hint::spin_loop();
        }
        let elapsed_ns = t0.elapsed().as_nanos().max(1);
        let c1 = unsafe { core::arch::x86_64::_rdtsc() };
        let delta = c1.wrapping_sub(c0) as u128;
        (delta as f64 * 1_000_000_000.0) / elapsed_ns as f64
    }

    fn execute_elf_and_read_clock(
        bin_path: &Path,
        runs: usize,
        tsc_hz: f64,
    ) -> Result<Vec<ClockReading>, String> {
        const PAGE: u64 = 4096;

        let image = fs::read(bin_path)
            .map_err(|e| format!("failed to read ELF `{}`: {e}", bin_path.display()))?;
        let elf = Elf::parse(&image)?;
        let segments = elf.segments()?;
        let sections = elf.sections()?;

        let (min_vaddr, max_vaddr) = segments.iter().fold((u64::MAX, 0u64), |(lo, hi), s| {
            (lo.min(s.vaddr), hi.max(s.vaddr.saturating_add(s.memsz)))
        });
        if min_vaddr >= max_vaddr {
            return Err("ELF has no valid PT_LOAD segments".to_owned());
        }

        let section = |name: &str| {
            elf::find(&sections, name).ok_or_else(|| format!("section `{name}` not found in ELF"))
        };
        let count_sec = section(".clock_count")?;
        let samples_sec = section(".clock_samples")?;
        if count_sec.size < 8 || samples_sec.size < 8 {
            return Err("invalid `.clock_count` or `.clock_samples` section size".to_owned());
        }
        let batch_vaddr = elf::find(&sections, ".clock_batch")
            .filter(|s| s.size >= 8)
            .map(|s| s.vaddr);

        let map_start = min_vaddr & !(PAGE - 1);
        let map_end = max_vaddr.next_multiple_of(PAGE);
        let map_len = (map_end - map_start) as usize;

        let mapping = sys::Mapping::fixed(map_start as usize, map_len).map_err(|errno| {
            format!("failed to mmap at 0x{map_start:x} for ELF (non-PIE binary): errno {errno}")
        })?;

        for seg in &segments {
            if seg.filesz > seg.memsz {
                return Err("ELF segment has filesz larger than memsz".to_owned());
            }
            let dst = (seg.vaddr - map_start) as usize;
            let copy = seg.filesz as usize;
            let src = usize::try_from(seg.offset)
                .ok()
                .and_then(|o| image.get(o..o.checked_add(copy)?))
                .ok_or_else(|| "segment slice out of bounds".to_owned())?;
            unsafe {
                ptr::copy_nonoverlapping(src.as_ptr(), mapping.ptr().add(dst), copy);
                ptr::write_bytes(
                    mapping.ptr().add(dst + copy),
                    0,
                    (seg.memsz - seg.filesz) as usize,
                );
            }
        }

        let base = mapping.ptr() as u64;
        let host = |vaddr: u64| base.wrapping_add(vaddr.wrapping_sub(map_start));
        let entry_fn = unsafe {
            core::mem::transmute::<usize, extern "C" fn() -> !>(host(elf.entry) as usize)
        };
        let count_ptr = host(count_sec.vaddr) as *mut u64;
        let samples_ptr = host(samples_sec.vaddr) as *const u64;
        let batch_ptr = batch_vaddr.map(|v| host(v) as *const u64);

        let cpu = Self::pick_cpu();
        let _pin = sys::CpuPin::engage(cpu)?;
        let ghz_start = Self::read_cpu_ghz(cpu);

        let at = ghz_start.map_or_else(String::new, |g| {
            format!(" @ {}", ui::paint(&format!("{g:.2} GHz"), ui::GREEN, true))
        });
        println!(
            "  {} pinned to {}{at}",
            ui::paint(icon::ARROW, ui::CYAN, true),
            ui::paint(&format!("cpu{cpu}"), ui::FG, true),
        );

        for _ in 0..WARMUP_RUNS {
            Self::fork_and_wait(entry_fn)?;
        }
        unsafe { ptr::write_volatile(count_ptr, 0) };

        for _ in 0..runs.max(1) {
            Self::fork_and_wait(entry_fn)?;
        }

        let pinned_ghz = match (ghz_start, Self::read_cpu_ghz(cpu)) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };

        let raw_count = unsafe { ptr::read_volatile(count_ptr) } as usize;
        let capacity = samples_sec.size as usize / size_of::<u64>();
        let count = raw_count.min(CLOCK_MAX_SAMPLES).min(capacity);
        let batch = batch_ptr
            .map_or(1, |p| unsafe { ptr::read_volatile(p) })
            .max(1) as f64;

        let ghz = pinned_ghz.or_else(|| (tsc_hz > 0.0).then_some(tsc_hz / 1_000_000_000.0));
        let readings = (0..count)
            .map(|i| {
                let raw = unsafe { ptr::read_volatile(samples_ptr.add(i)) };
                let cycles = raw as f64 / batch;
                let ns = if tsc_hz > 0.0 {
                    Some(cycles * 1_000_000_000.0 / tsc_hz)
                } else {
                    None
                };
                ClockReading {
                    ghz,
                    cycles: Some(cycles),
                    ns,
                }
            })
            .collect();

        Ok(readings)
    }

    fn percentile(sorted: &[f64], num: usize, den: usize) -> f64 {
        let len = sorted.len();
        if len == 0 {
            return 0.0;
        }
        let rank = (num * len).div_ceil(den).clamp(1, len);
        sorted[rank - 1]
    }

    fn log_ratio(value: f64, high: f64) -> f64 {
        if high <= 1.0 {
            0.0
        } else {
            value.max(1.0).ln() / high.ln()
        }
    }

    fn print_clock_summary(example: &str, readings: &[ClockReading]) {
        let mut cycles: Vec<f64> = readings.iter().filter_map(|r| r.cycles).collect();
        if cycles.is_empty() {
            return;
        }
        let mut ns: Vec<f64> = readings.iter().filter_map(|r| r.ns).collect();
        cycles.sort_unstable_by(f64::total_cmp);
        ns.sort_unstable_by(f64::total_cmp);

        let count = cycles.len();
        let ghz = readings.iter().find_map(|r| r.ghz);
        let median = Self::percentile(&cycles, 50, 100);
        let slowest = cycles[count - 1];

        let pick = |f: fn(&[f64]) -> f64| (f(&cycles), (!ns.is_empty()).then(|| f(&ns)));
        let mut rows: Vec<SummaryRow> = Vec::with_capacity(6);
        let mut add = |label: &'static str, f: fn(&[f64]) -> f64, from: Rgb, to: Rgb| {
            let (cycles, ns) = pick(f);
            rows.push(SummaryRow {
                label,
                cycles,
                ns,
                from,
                to,
            });
        };
        add("fastest", |v| v[0], ui::TEAL, ui::GREEN);
        add(
            "median",
            |v| Self::percentile(v, 50, 100),
            ui::BLUE,
            ui::CYAN,
        );
        if count >= 100 {
            add("p99", |v| Self::percentile(v, 99, 100), ui::CYAN, ui::BLUE);
        }
        if count >= 10_000 {
            add(
                "p99.99",
                |v| Self::percentile(v, 9_999, 10_000),
                ui::MAGENTA,
                ui::PURPLE,
            );
        }
        add("slowest", |v| v[v.len() - 1], ui::RED, ui::PINK);
        add(
            "average",
            |v| v.iter().sum::<f64>() / v.len() as f64,
            ui::YELLOW,
            ui::ORANGE,
        );

        let meta = match ghz {
            Some(g) => format!("{example} · {g:.2} GHz"),
            None => example.to_owned(),
        };
        println!(
            "{}\n",
            ui::heading(icon::CLOCK, "CLOCK SUMMARY", &meta, (ui::BLUE, ui::MAGENTA))
        );
        println!(
            "  {} {} {}    {} {} {}\n",
            ui::paint(icon::REPEAT, ui::BLUE, true),
            ui::paint("repeats", ui::COMMENT, false),
            ui::gradient(&ui::group(&REPETITIONS.to_string()), ui::FG, ui::CYAN, true),
            ui::paint(icon::CHART, ui::MAGENTA, true),
            ui::paint("samples", ui::COMMENT, false),
            ui::gradient(&ui::group(&count.to_string()), ui::FG, ui::MAGENTA, true),
        );

        println!(
            "  {}  {}  {}  {}  {}",
            ui::cell("METRIC", 9, Align::Left, ui::COMMENT, true),
            ui::cell("CYCLES", 14, Align::Right, ui::COMMENT, true),
            ui::cell("TIME (ns)", 14, Align::Right, ui::COMMENT, true),
            ui::cell("× MEDIAN", 8, Align::Right, ui::COMMENT, true),
            ui::cell("LOG SCALE", 22, Align::Left, ui::COMMENT, true),
        );
        println!("{}", ui::rule());

        for row in &rows {
            let cycles_text = ui::fixed(row.cycles, 2);
            let ns_text = row.ns.map_or_else(|| "n/a".to_owned(), |n| ui::fixed(n, 2));
            let ratio = if median > 0.0 {
                format!("{:.2}×", row.cycles / median)
            } else {
                "n/a".to_owned()
            };
            println!(
                "  {}  {}  {}  {}  {}",
                ui::gcell(row.label, 9, Align::Left, row.from, row.to, true),
                ui::gcell(&cycles_text, 14, Align::Right, row.from, row.to, true),
                ui::gcell(&ns_text, 14, Align::Right, row.from, row.to, true),
                ui::cell(&ratio, 8, Align::Right, ui::DARK5, false),
                ui::bar(Self::log_ratio(row.cycles, slowest), 22, row.from, row.to),
            );
        }
        println!("{}\n", ui::rule());

        let low = cycles[0];
        let (high, edge) = if count >= 100 {
            (Self::percentile(&cycles, 99, 100), "p99")
        } else {
            (slowest, "max")
        };
        let span = high - low;
        let mut bins = vec![0u64; HIST_BINS];
        for &v in cycles.iter().take_while(|&&v| v <= high) {
            let idx = if span > 0.0 {
                (((v - low) / span) * (HIST_BINS - 1) as f64) as usize
            } else {
                0
            };
            bins[idx.min(HIST_BINS - 1)] += 1;
        }
        println!(
            "  {} {}  {}  {} {}\n",
            ui::paint(icon::CHART, ui::BLUE1, true),
            ui::cell(&format!("{low:.2}"), 8, Align::Right, ui::DARK5, false),
            ui::sparkline(&bins, ui::BLUE, ui::PINK),
            ui::paint(&format!("{high:.2}"), ui::DARK5, false),
            ui::paint(edge, ui::COMMENT, false),
        );
    }

    fn group_of(name: &str) -> usize {
        if name.starts_with(".text") {
            0
        } else if name.starts_with(".rodata") {
            1
        } else if name.starts_with(".data") || name.starts_with(".tdata") {
            2
        } else if name.starts_with(".debug") || matches!(name, ".symtab" | ".strtab" | ".shstrtab")
        {
            3
        } else {
            4
        }
    }

    fn build_binary_metrics_string(
        bin_path: &Path,
        name: &str,
        funcs: &[asm::Function],
    ) -> Result<String, String> {
        const GROUPS: [(&str, Rgb); 5] = [
            ("code", ui::BLUE),
            ("rodata", ui::TEAL),
            ("data", ui::YELLOW),
            ("debug", ui::MAGENTA),
            ("other", ui::DARK5),
        ];
        const RUST_PREFIXES: [&str; 9] = [
            "__rust",
            "__rustc",
            "_Unwind",
            "_ZN",
            "core",
            "alloc",
            "compiler_builtins",
            "rust_begin_unwind",
            "rust_eh_personality",
        ];

        let image = fs::read(bin_path).map_err(|e| e.to_string())?;
        let total = image.len() as u64;
        let elf = Elf::parse(&image)?;
        let sections = elf.sections().unwrap_or_default();
        let symbols = elf.symbols(&sections).unwrap_or_default();

        let mut groups = [0u64; 5];
        for s in sections.iter().filter(|s| s.kind != 0 && s.kind != 8) {
            groups[Self::group_of(&s.name)] += s.size;
        }
        let listed: u64 = groups.iter().sum();
        groups[4] += total.saturating_sub(listed);

        let mut by_size: Vec<(&str, u64)> = sections
            .iter()
            .filter(|s| s.size > 0 && !s.name.is_empty())
            .map(|s| (s.name.as_str(), s.size))
            .collect();
        by_size.sort_by_key(|x| std::cmp::Reverse(x.1));

        let mut symbols: Vec<(String, u64)> = symbols
            .into_iter()
            .filter(|(n, _)| !RUST_PREFIXES.iter().any(|p| n.starts_with(p)))
            .collect();
        symbols.sort_by_key(|x| std::cmp::Reverse(x.1));

        let mut out = String::new();
        let _ = writeln!(
            out,
            "{}\n",
            ui::heading(icon::DB, "BINARY METRICS", name, (ui::BLUE, ui::MAGENTA))
        );
        let _ = writeln!(
            out,
            "  {} {}  {}\n  {}\n",
            ui::paint(icon::TAG, ui::YELLOW, true),
            ui::gradient(&ui::size(total), ui::FG, ui::ORANGE, true),
            ui::paint(
                &format!(
                    "total · {} sections · {} symbols",
                    sections.len(),
                    symbols.len()
                ),
                ui::DARK5,
                false
            ),
            ui::stacked(
                &GROUPS
                    .iter()
                    .zip(&groups)
                    .map(|(&(_, color), &size)| (size, color))
                    .collect::<Vec<_>>(),
                ui::RULE_WIDTH - 2,
            ),
        );

        for (&(label, color), &size) in GROUPS.iter().zip(&groups) {
            let share = size as f64 / total.max(1) as f64;
            let _ = writeln!(
                out,
                "  {}  {}  {}  {}  {}",
                ui::dot(color),
                ui::cell(label, 8, Align::Left, ui::FG_DARK, false),
                ui::cell(&ui::size(size), 10, Align::Right, ui::FG, true),
                ui::cell(
                    &format!("{:.1}%", share * 100.0),
                    7,
                    Align::Right,
                    ui::DARK5,
                    false
                ),
                ui::bar(share, BAR_WIDTH, color, ui::lerp(color, ui::FG, 0.35)),
            );
        }
        out.push('\n');

        let ranked = |title: &str, glyph: &str, accent: (Rgb, Rgb), rows: &[(&str, u64)]| {
            let mut block = String::new();
            let max = rows.first().map_or(1, |r| r.1).max(1);
            let _ = writeln!(block, "{}\n", ui::heading(glyph, title, "", accent));
            for &(label, size) in rows {
                let _ = writeln!(
                    block,
                    "  {}  {}  {}",
                    ui::cell(
                        &ui::truncate(label, 34),
                        34,
                        Align::Left,
                        ui::FG_DARK,
                        false
                    ),
                    ui::cell(&ui::size(size), 10, Align::Right, ui::FG, true),
                    ui::bar(size as f64 / max as f64, BAR_WIDTH, accent.0, accent.1),
                );
            }
            block.push('\n');
            block
        };

        let top_sections: Vec<(&str, u64)> = by_size.iter().take(6).copied().collect();
        out.push_str(&ranked(
            "TOP SECTIONS",
            icon::LAYERS,
            (ui::MAGENTA, ui::PURPLE),
            &top_sections,
        ));

        let top_symbols: Vec<(&str, u64)> = symbols
            .iter()
            .take(6)
            .map(|(n, s)| (n.as_str(), *s))
            .collect();
        if !top_symbols.is_empty() {
            out.push_str(&ranked(
                "TOP SYMBOLS",
                icon::TAG,
                (ui::TEAL, ui::GREEN),
                &top_symbols,
            ));
        }

        let (total_insts, mix) = asm::mix(funcs);
        if total_insts > 0 {
            let _ = writeln!(
                out,
                "{}\n",
                ui::heading(
                    icon::CHART,
                    "INSTRUCTION MIX",
                    &format!("{} total", ui::group(&total_insts.to_string())),
                    (ui::YELLOW, ui::ORANGE),
                )
            );
            let max = mix.first().map_or(1, |r| r.1).max(1);
            for (mnemonic, n) in mix.iter().take(8) {
                let (from, to) = asm::Kind::of(mnemonic).palette();
                let share = *n as f64 / total_insts as f64;
                let _ = writeln!(
                    out,
                    "  {}  {}  {}  {}",
                    ui::gcell(mnemonic, 12, Align::Left, from, to, true),
                    ui::cell(&ui::group(&n.to_string()), 8, Align::Right, ui::FG, true),
                    ui::cell(
                        &format!("{:.1}%", share * 100.0),
                        7,
                        Align::Right,
                        ui::DARK5,
                        false
                    ),
                    ui::bar(*n as f64 / max as f64, BAR_WIDTH, from, to),
                );
            }
            out.push('\n');
        }

        Ok(out)
    }

    fn finish(mut cmd: Command, label: &str) -> Result<(), String> {
        let status = cmd
            .status()
            .map_err(|e| format!("failed to spawn `{label}`: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("`{label}` exited with status {status}"))
        }
    }

    fn scrub_cargo_env(cmd: &mut Command) {
        for (key, _) in std::env::vars_os() {
            if key.to_str().is_some_and(|k| k.starts_with("CARGO_")) {
                cmd.env_remove(key);
            }
        }
    }

    fn build_example(
        root: &Path,
        file_name: &str,
        cfg: &ExampleRunConfig<'_>,
    ) -> Result<(), String> {
        let subcmd = if cfg.parse_clock {
            "build"
        } else {
            cfg.cargo_subcommand
        };

        let mut cmd = Command::new("cargo");
        cmd.current_dir(root)
            .arg(subcmd)
            .args(["-p", "kyaaa", "--example", file_name])
            .args(cfg.extra_args)
            .args(["--release", "--target", TARGET_TRIPLE]);

        if !cfg.features.is_empty() {
            cmd.args(["--features", &cfg.features.join(",")]);
        }

        Self::finish(cmd, &format!("cargo {subcmd} --example {file_name}"))
    }

    pub fn run_test(lib: &str) -> Result<(), String> {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(Self::workspace_root())
            .args(["test", "-p", "kyaaa", "--lib"]);

        if lib != "all" {
            cmd.arg(lib);
        }

        Self::finish(cmd, "cargo test")
    }

    pub fn run_targets(targets: &[String], cfg: &ExampleRunConfig<'_>) -> Result<(), String> {
        if targets.is_empty() {
            println!("{}", ui::warn("no `.rs` examples found in `examples/`"));
            return Ok(());
        }

        let root = Self::workspace_root();
        let total = targets.len();
        let total_runs = if cfg.parse_clock { 1 } else { cfg.runs.max(1) };
        let tsc_hz = if cfg.parse_clock {
            Self::read_tsc_hz()
        } else {
            0.0
        };

        let meta = format!("{total} example(s) · {total_runs} run(s) each");
        println!(
            "{}\n",
            ui::heading(
                icon::PLAY,
                &cfg.action.to_uppercase(),
                &meta,
                (ui::CYAN, ui::BLUE)
            )
        );

        let mut failed = Vec::new();

        for (i, name) in targets.iter().enumerate() {
            println!("{}", ui::step(i + 1, total, name));

            if let Err(err) = Self::build_example(&root, name, cfg) {
                eprintln!("\n{}\n", ui::err(&err));
                failed.push(name.clone());
                continue;
            }

            let bin_path = Self::example_binary_path(&root, name);

            if !cfg.parse_clock {
                let funcs = asm::disassemble(&bin_path).unwrap_or_else(|e| {
                    eprintln!("{}", ui::warn(&e));
                    Vec::new()
                });
                if !funcs.is_empty() {
                    println!("{}", asm::render(&funcs, name));
                }
                match Self::build_binary_metrics_string(&bin_path, name, &funcs) {
                    Ok(metrics) => println!("{metrics}"),
                    Err(e) => eprintln!("{}", ui::warn(&e)),
                }
                continue;
            }

            match Self::execute_elf_and_read_clock(&bin_path, total_runs, tsc_hz) {
                Ok(readings) if !readings.is_empty() => {
                    Self::print_clock_summary(name, &readings);
                }
                Ok(_) => println!(
                    "{}",
                    ui::warn(&format!(
                        "0 clock samples recorded in `{}`",
                        bin_path.display()
                    ))
                ),
                Err(err) => {
                    eprintln!("\n{}\n", ui::err(&err));
                    failed.push(name.clone());
                }
            }
        }

        if failed.is_empty() {
            println!("{}", ui::ok(&format!("all {total} example(s) succeeded")));
            Ok(())
        } else {
            Err(format!("Failed examples: {}", failed.join(", ")))
        }
    }

    pub fn asm_config(runs: usize) -> ExampleRunConfig<'static> {
        ExampleRunConfig {
            action: "kmain disassembly dump",
            cargo_subcommand: "build",
            extra_args: &[],
            features: &["example"],
            parse_clock: false,
            runs,
        }
    }

    pub fn run_kani(
        package: &str,
        harness: Option<&str>,
        solver: &str,
        export_json: Option<&str>,
    ) -> Result<(), String> {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(Self::workspace_root()).args([
            "kani",
            "--package",
            package,
            "--solver",
            solver,
        ]);

        if let Some(h) = harness {
            cmd.args(["--harness", h]);
        }

        if let Some(path) = export_json {
            cmd.args(["-Z", "unstable-options", "--export-json", path]);
        }

        Self::finish(cmd, "cargo kani")
    }

    pub fn run_example(file_name: &str, cfg: &ExampleRunConfig<'_>) -> Result<(), String> {
        Self::run_targets(&[file_name.to_owned()], cfg)
    }

    pub fn run_all_examples(cfg: &ExampleRunConfig<'_>) -> Result<(), String> {
        let names = Self::discover_examples()?;
        Self::run_targets(&names, cfg)
    }

    pub fn run_fuzz(
        target: &str,
        dict: Option<&str>,
        max_total_time: usize,
        runs: Option<usize>,
    ) -> Result<(), String> {
        let root = Self::workspace_root();
        let fuzz_dir = root.join("fuzz");

        let mut cmd = Command::new("cargo");
        cmd.current_dir(&fuzz_dir)
            .args(["+nightly", "fuzz", "run", target, "--"]);
        Self::scrub_cargo_env(&mut cmd);

        if let Some(d) = dict {
            let dict_path = Path::new(d);
            let resolved = if dict_path.is_absolute() {
                dict_path.to_path_buf()
            } else if let Ok(stripped) = dict_path.strip_prefix("fuzz/") {
                fuzz_dir.join(stripped)
            } else {
                root.join(dict_path)
            };
            cmd.arg(format!("-dict={}", resolved.display()));
        }
        if max_total_time > 0 {
            cmd.arg(format!("-max_total_time={max_total_time}"));
        }
        if let Some(r) = runs {
            cmd.arg(format!("-runs={r}"));
        }

        Self::finish(cmd, "cargo +nightly fuzz")
    }

    pub fn run_bench(filter: &str) -> Result<(), String> {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(Self::workspace_root()).args([
            "+nightly",
            "test",
            "-p",
            "kyaaa",
            "--lib",
            "--features",
            "bench",
        ]);
        Self::scrub_cargo_env(&mut cmd);

        if filter != "all" {
            cmd.arg(filter);
        }

        cmd.args(["--", "--bench"]);

        Self::finish(cmd, "cargo +nightly test -- --bench")
    }

    pub fn clock_config(runs: usize) -> ExampleRunConfig<'static> {
        ExampleRunConfig {
            action: "clock example runner",
            cargo_subcommand: "run",
            extra_args: &[],
            features: &["clock", "example"],
            parse_clock: true,
            runs,
        }
    }

    fn read_sysfs_trimmed(path: &str) -> Option<String> {
        fs::read_to_string(path).ok().map(|s| s.trim().to_owned())
    }

    fn read_sysfs_khz(path: &str) -> Option<u64> {
        Self::read_sysfs_trimmed(path)?.parse().ok()
    }

    fn read_percpu_stat() -> Vec<(usize, u64, u64)> {
        let Ok(content) = fs::read_to_string("/proc/stat") else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for line in content.lines() {
            let Some(rest) = line.strip_prefix("cpu") else {
                continue;
            };
            let Some((idx, values)) = rest.split_once(' ') else {
                continue;
            };
            let Ok(idx) = idx.parse::<usize>() else {
                continue;
            };
            let nums: Vec<u64> = values
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if nums.len() < 4 {
                continue;
            }
            let total: u64 = nums.iter().take(8).sum();
            let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
            out.push((idx, total, idle));
        }
        out
    }

    fn sample_percpu_usage(duration: Duration) -> HashMap<usize, f64> {
        let before: HashMap<usize, (u64, u64)> = Self::read_percpu_stat()
            .into_iter()
            .map(|(i, t, idle)| (i, (t, idle)))
            .collect();
        std::thread::sleep(duration);

        let mut result = HashMap::new();
        for (idx, total, idle) in Self::read_percpu_stat() {
            if let Some(&(t1, idle1)) = before.get(&idx) {
                let dt = total.saturating_sub(t1);
                let didle = idle.saturating_sub(idle1);
                if dt > 0 {
                    result.insert(idx, dt.saturating_sub(didle) as f64 / dt as f64 * 100.0);
                }
            }
        }
        result
    }

    fn collect_cpu_profile(usage: &HashMap<usize, f64>) -> Result<Vec<CpuProfile>, String> {
        let base = "/sys/devices/system/cpu";
        let entries = fs::read_dir(base).map_err(|e| format!("failed to read {base}: {e}"))?;

        let mut rows: Vec<CpuProfile> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name();
                let idx = name.to_str()?.strip_prefix("cpu")?.parse::<usize>().ok()?;
                let cpufreq = format!("{base}/cpu{idx}/cpufreq");
                let online = fs::read_to_string(format!("{base}/cpu{idx}/online"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .is_none_or(|v| v == 1);

                Some(CpuProfile {
                    idx,
                    online,
                    cur_khz: Self::read_sysfs_khz(&format!("{cpufreq}/scaling_cur_freq")),
                    min_khz: Self::read_sysfs_khz(&format!("{cpufreq}/cpuinfo_min_freq")),
                    max_khz: Self::read_sysfs_khz(&format!("{cpufreq}/cpuinfo_max_freq")),
                    governor: Self::read_sysfs_trimmed(&format!("{cpufreq}/scaling_governor")),
                    usage_pct: if online {
                        usage.get(&idx).copied()
                    } else {
                        None
                    },
                })
            })
            .collect();

        rows.sort_by_key(|r| r.idx);
        Ok(rows)
    }

    fn cpu_profile_parts() -> Result<(String, String), String> {
        let usage = Self::sample_percpu_usage(Duration::from_millis(200));
        let rows = Self::collect_cpu_profile(&usage)?;
        if rows.is_empty() {
            return Err("no CPUs found under /sys/devices/system/cpu".to_owned());
        }

        let pinned = std::env::var(CPU_ENV)
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok());

        let online = rows.iter().filter(|r| r.online).count();
        let freqs: Vec<f64> = rows
            .iter()
            .filter_map(|r| r.cur_khz)
            .map(|k| k as f64 / 1e6)
            .collect();
        let avg = if freqs.is_empty() {
            0.0
        } else {
            freqs.iter().sum::<f64>() / freqs.len() as f64
        };
        let meta = format!("{online}/{} online · {avg:.2} GHz avg", rows.len());

        let mut body = String::with_capacity(4096);
        let _ = writeln!(
            body,
            "    {}  {}  {}  {}",
            ui::cell("CPU", 6, Align::Left, ui::COMMENT, true),
            ui::cell("FREQ", 8, Align::Right, ui::COMMENT, true),
            ui::cell("RANGE", 13, Align::Left, ui::COMMENT, true),
            ui::cell("LOAD", 22, Align::Left, ui::COMMENT, true),
        );
        let _ = writeln!(body, "{}", ui::rule());

        for cpu in &rows {
            let is_pinned = pinned == Some(cpu.idx);
            let pin = if is_pinned {
                ui::paint("▸ ", ui::CYAN, true)
            } else {
                "  ".to_owned()
            };
            let label = format!("cpu{}", cpu.idx);
            let name = if is_pinned {
                ui::gcell(&label, 6, Align::Left, ui::CYAN, ui::BLUE, true)
            } else {
                ui::cell(&label, 6, Align::Left, ui::FG, true)
            };

            if !cpu.online {
                let _ = writeln!(
                    body,
                    "  {pin}{name}  {}",
                    ui::paint("offline", ui::COMMENT, false)
                );
                continue;
            }

            let (freq_text, freq_color) = match cpu.cur_khz {
                Some(cur) => {
                    let t = match (cpu.min_khz, cpu.max_khz) {
                        (Some(lo), Some(hi)) if hi > lo => {
                            cur.saturating_sub(lo) as f64 / (hi - lo) as f64
                        }
                        _ => 0.0,
                    };
                    (
                        format!("{:.2} GHz", cur as f64 / 1e6),
                        ui::lerp(ui::BLUE, ui::ORANGE, t),
                    )
                }
                None => ("n/a".to_owned(), ui::COMMENT),
            };

            let range_text = match (cpu.min_khz, cpu.max_khz) {
                (Some(lo), Some(hi)) => {
                    format!("{:.2}–{:.2} GHz", lo as f64 / 1e6, hi as f64 / 1e6)
                }
                _ => "n/a".to_owned(),
            };

            let load = match cpu.usage_pct {
                Some(u) => {
                    let ratio = u / 100.0;
                    format!(
                        "{}  {}",
                        ui::bar(ratio, 14, ui::GREEN, ui::heat(ratio)),
                        ui::cell(&format!("{u:.1}%"), 6, Align::Right, ui::heat(ratio), true),
                    )
                }
                None => ui::paint("n/a", ui::COMMENT, false),
            };

            let governor = cpu.governor.as_deref().unwrap_or("n/a");
            let _ = writeln!(
                body,
                "  {pin}{name}  {}  {}  {load}  {}",
                ui::cell(&freq_text, 8, Align::Right, freq_color, true),
                ui::cell(&range_text, 13, Align::Left, ui::DARK5, false),
                ui::paint(governor, ui::FG_DARK, false),
            );
        }

        let _ = writeln!(body, "{}", ui::rule());
        if let Some(p) = pinned {
            let _ = writeln!(
                body,
                "\n  {} {} {} {}",
                ui::paint(icon::ARROW, ui::CYAN, true),
                ui::paint(&format!("cpu{p}"), ui::FG, true),
                ui::paint("is pinned via", ui::COMMENT, false),
                ui::paint(&format!("{CPU_ENV}={p}"), ui::CYAN, false),
            );
        }

        Ok((meta, body))
    }

    pub fn build_cpu_profile_string() -> Result<String, String> {
        let (meta, body) = Self::cpu_profile_parts()?;
        Ok(format!(
            "{}\n\n{body}",
            ui::heading(icon::CPU, "CPU PROFILE", &meta, (ui::BLUE, ui::CYAN))
        ))
    }

    pub fn show_cpu_profile() -> Result<(), String> {
        print!("{}", Self::build_cpu_profile_string()?);
        Ok(())
    }

    pub fn watch_cpu_profile(interval_ms: u64) -> ! {
        let interval = Duration::from_millis(interval_ms.max(100));
        print!("\x1b[2J\x1b[H");

        loop {
            if let Ok((meta, body)) = Self::cpu_profile_parts() {
                let meta = format!("{meta} · every {}ms · ctrl+c to quit", interval.as_millis());
                let mut frame = String::with_capacity(body.len() + 256);
                let _ = writeln!(
                    frame,
                    "{}\x1b[K\n\x1b[K",
                    ui::heading(icon::CPU, "CPU WATCH", &meta, (ui::MAGENTA, ui::BLUE))
                );
                for line in body.lines() {
                    let _ = writeln!(frame, "{line}\x1b[K");
                }
                print!("\x1b[H{frame}\x1b[J");
                let _ = std::io::stdout().flush();
            }

            std::thread::sleep(interval);
        }
    }
}
