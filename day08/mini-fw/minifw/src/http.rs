//! Request và Response tối giản. ĐÃ VIẾT SẴN, chỉ đọc.
//! (Ngày 16 trở đi dùng Request/Response thật của axum.)

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    Get,
    Post,
    Delete,
}

#[derive(Debug, Clone)]
pub struct Request {
    pub method: Method,
    pub path: String,
    /// User đã đăng nhập (ở framework thật: lấy từ JWT). `None`: chưa đăng nhập.
    pub user_id: Option<u64>,
    pub body: String,
}

impl Request {
    pub fn get(path: &str) -> Self {
        Self {
            method: Method::Get,
            path: path.to_string(),
            user_id: None,
            body: String::new(),
        }
    }

    pub fn post(path: &str, body: &str) -> Self {
        Self {
            method: Method::Post,
            path: path.to_string(),
            user_id: None,
            body: body.to_string(),
        }
    }

    pub fn delete(path: &str) -> Self {
        Self {
            method: Method::Delete,
            path: path.to_string(),
            user_id: None,
            body: String::new(),
        }
    }

    /// Request này do user `id` gửi. Dùng nối tiếp: `Request::get("/x").as_user(1)`.
    pub fn as_user(mut self, id: u64) -> Self {
        self.user_id = Some(id);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

impl Response {
    pub fn ok(body: impl Into<String>) -> Self {
        Self {
            status: 200,
            body: body.into(),
        }
    }

    pub fn created(body: impl Into<String>) -> Self {
        Self {
            status: 201,
            body: body.into(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: 400,
            body: message.into(),
        }
    }

    pub fn unauthorized() -> Self {
        Self {
            status: 401,
            body: "unauthorized".into(),
        }
    }

    pub fn not_found() -> Self {
        Self {
            status: 404,
            body: "not_found".into(),
        }
    }
}
