#[derive(Debug)]
pub struct HttpResponse {
    status_code: HttpStatusCode,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl HttpResponse {
    pub fn new(status_code: HttpStatusCode, headers: Vec<(String, String)>, body: Vec<u8>) -> Self {
        HttpResponse {
            status_code,
            headers,
            body,
        }
    }
}

pub struct HttpSerializer;
impl HttpSerializer {
    pub fn serialize(res: &HttpResponse) -> Vec<u8> {
        let mut buf: Vec<u8> = Vec::with_capacity(res.body.len() + 256);
        buf.extend(b"HTTP/1.1 ");
        buf.extend(res.status_code.as_status_bytes());
        buf.extend(b"\r\n");
        for (key, value) in &res.headers {
            buf.extend(key.as_bytes());
            buf.extend(b": ");
            buf.extend(value.as_bytes());
            buf.extend(b"\r\n");
        }
        buf.extend(b"\r\n");
        buf.extend(res.body.as_slice());
        buf
    }
}

#[derive(Debug, Copy, Clone)]
pub enum HttpStatusCode {
    Ok,
    Created,
    Forbidden,
    NotFound,
    InternalServerError,
}

impl HttpStatusCode {
    pub fn as_status_bytes(self) -> &'static [u8] {
        match self {
            HttpStatusCode::Ok => b"200 OK",
            HttpStatusCode::Created => b"201 Created",
            HttpStatusCode::Forbidden => b"403 Forbidden",
            HttpStatusCode::NotFound => b"404 Not Found",
            HttpStatusCode::InternalServerError => b"500 Internal Server Error",
        }
    }
}
