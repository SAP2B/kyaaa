#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpBytes {
    V4([u8; 4]),
    V6([u8; 16]),
}

impl IpBytes {
    pub const fn v4(a: u8, b: u8, c: u8, d: u8) -> Self {
        Self::V4([a, b, c, d])
    }

    pub const fn v6(bytes: [u8; 16]) -> Self {
        Self::V6(bytes)
    }

    pub const fn loopback_v4() -> Self {
        Self::V4([127, 0, 0, 1])
    }

    pub const fn loopback_v6() -> Self {
        Self::V6([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1])
    }
}

pub struct HttpRequest<'r> {
    pub peer_ip: IpBytes,
    pub method: &'r [u8],
    pub path: &'r [u8],
    pub body: &'r [u8],
}

pub struct HttpResponse<'a> {
    pub status: u16,
    pub body: &'a [u8],
}

pub type HttpHandler<'r> =
    for<'a> fn(req: &'a HttpRequest<'r>, scratch: &'a mut [u8]) -> HttpResponse<'a>;

pub struct Route<'r> {
    pub method: &'r [u8],
    pub path: &'r [u8],
    pub handler: HttpHandler<'r>,
}

pub struct KyaaaServer<'r, const ROUTES: usize = 0> {
    pub ip: IpBytes,
    pub port: u16,
    routes: [Route<'r>; ROUTES],
}

impl<'r, const ROUTES: usize> KyaaaServer<'r, ROUTES> {
    #[inline(always)]
    pub const fn new(ip: IpBytes, port: u16, routes: [Route<'r>; ROUTES]) -> Self {
        Self { ip, port, routes }
    }

    #[inline(always)]
    pub fn dispatch<'a>(
        &self,
        req: &'a HttpRequest<'r>,
        scratch: &'a mut [u8],
        not_found: Option<HttpResponse<'a>>,
    ) -> HttpResponse<'a> {
        for route in &self.routes {
            if route.path == req.path && route.method == req.method {
                return (route.handler)(req, scratch);
            }
        }
        not_found.unwrap_or(HttpResponse {
            status: 404,
            body: b"Not Found",
        })
    }
}
