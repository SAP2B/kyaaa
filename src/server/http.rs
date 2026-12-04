#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpErr {
    Short = 1,
    Mismatch = 2,
    Malformed = 3,
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Http<'a>(pub &'a [u8]);

pub struct ParsedReq<'a> {
    pub method: &'a [u8],
    pub path: &'a [u8],
    pub headers_raw: &'a [u8],
    pub body: &'a [u8],
    pub consumed: usize,
}

fn find_byte(buf: &[u8], from: usize, needle: u8) -> Option<usize> {
    buf.get(from..)?
        .iter()
        .position(|&b| b == needle)
        .map(|i| from + i)
}

fn find_crlf(buf: &[u8], from: usize) -> Result<usize, HttpErr> {
    let w = Wire::http().get();
    let mut pos = from;
    while let Some(cr) = find_byte(buf, pos, w.cr) {
        let next = buf.get(cr + 1).ok_or(HttpErr::Short)?;
        if *next == w.lf {
            return Ok(cr);
        }
        pos = cr + 1;
    }
    Err(HttpErr::Short)
}

impl<'a> Http<'a> {
    pub const fn new(raw: &'a [u8]) -> Self {
        Self(raw)
    }

    pub fn parse_method(self) -> Result<(&'a [u8], &'a [u8]), HttpErr> {
        if self.0.is_empty() {
            return Err(HttpErr::Short);
        }

        for m in Methods.entries() {
            let wlen = m.wire_len as usize;
            if self.0.len() < wlen {
                continue;
            }
            if self.0.starts_with(m.bytes) && self.0[m.bytes.len()] == Wire::http().get().sp {
                return Ok((m.bytes, &self.0[wlen..]));
            }
        }

        let max_wire = Methods
            .entries()
            .iter()
            .map(|m| m.wire_len as usize)
            .max()
            .unwrap_or(0);
        if self.0.len() < max_wire {
            Err(HttpErr::Short)
        } else {
            Err(HttpErr::Mismatch)
        }
    }

    pub fn parse_request_line(self) -> Result<(&'a [u8], &'a [u8], &'a [u8]), HttpErr> {
        let sp = Wire::http().get().sp;
        let (method, rest) = self.parse_method()?;

        let sp_idx = find_byte(rest, 0, sp).ok_or(HttpErr::Short)?;
        if sp_idx == 0 {
            return Err(HttpErr::Malformed);
        }
        let path = &rest[..sp_idx];
        let after_path = &rest[sp_idx + 1..];

        let line_end = find_crlf(after_path, 0)?;
        let version = &after_path[..line_end];
        if version != Wire::http().get().http11 {
            return Err(HttpErr::Mismatch);
        }

        Ok((method, path, &after_path[line_end + 2..]))
    }

    pub fn parse_basic(self) -> Result<ParsedReq<'a>, HttpErr> {
        let w = Wire::http().get();
        let (method, path, mut cur) = self.parse_request_line()?;
        let headers_start = cur;
        let mut content_len: usize = 0;

        loop {
            let line_end = find_crlf(cur, 0)?;
            if line_end == 0 {
                let headers_end = cur.as_ptr() as usize - headers_start.as_ptr() as usize;
                let headers_raw = &headers_start[..headers_end];
                let body_start = &cur[2..];

                if body_start.len() < content_len {
                    return Err(HttpErr::Short);
                }

                let body = &body_start[..content_len];
                let consumed = body.as_ptr() as usize + body.len() - self.0.as_ptr() as usize;

                return Ok(ParsedReq {
                    method,
                    path,
                    headers_raw,
                    body,
                    consumed,
                });
            }

            let line = &cur[..line_end];
            if let Some(colon) = line.iter().position(|&b| b == w.colon) {
                let name = &line[..colon];
                if name.eq_ignore_ascii_case(CommonHeaders::content_length().get().lower) {
                    let val = trim_ows(&line[colon + 1..]);
                    content_len = parse_usize_ascii(val)?;
                }
            }

            cur = &cur[line_end + 2..];
        }
    }
}

fn trim_ows(mut s: &[u8]) -> &[u8] {
    while let Some(&b) = s.first() {
        if b == b' ' || b == b'\t' {
            s = &s[1..];
        } else {
            break;
        }
    }
    while let Some(&b) = s.last() {
        if b == b' ' || b == b'\t' {
            s = &s[..s.len() - 1];
        } else {
            break;
        }
    }
    s
}

fn parse_usize_ascii(s: &[u8]) -> Result<usize, HttpErr> {
    if s.is_empty() {
        return Err(HttpErr::Malformed);
    }
    let mut n = 0usize;
    for &b in s {
        if !b.is_ascii_digit() {
            return Err(HttpErr::Malformed);
        }
        n = n
            .checked_mul(10)
            .and_then(|acc| acc.checked_add((b - b'0') as usize))
            .ok_or(HttpErr::Malformed)?;
    }
    Ok(n)
}
