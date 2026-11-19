//! HW-RS-05-BUILDER: сборка HTTP-запроса.
//! Поля билдера и тела функций заполняет ученик.

pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub user_agent: Option<String>,
    pub timeout_secs: Option<u64>,
    pub retries: Option<u32>,
}

pub struct HttpRequestBuilder {
    method: String,
    url: String,
    user_agent: Option<String>,
    timeout_secs: Option<u64>,
    retries: Option<u32>,
}

impl HttpRequest {
    pub fn builder(method: String, url: String) -> HttpRequestBuilder {
        HttpRequestBuilder {
            method,
            url,
            user_agent: None,
            timeout_secs: None,
            retries: None,
        }
    }
}

impl HttpRequestBuilder {
    pub fn user_agent(mut self, user_agent: String) -> Self {
        self.user_agent = Some(user_agent);
        self
    }

    pub fn timeout_secs(mut self, seconds: u64) -> Self {
        self.timeout_secs = Some(seconds);
        self
    }

    pub fn retries(mut self, retries: u32) -> Self {
        self.retries = Some(retries);
        self
    }

    pub fn build(self) -> HttpRequest {
        HttpRequest {
            url: self.url,
            method: self.method,
            retries: self.retries,
            timeout_secs: self.timeout_secs,
            user_agent: self.user_agent,
        }
    }
}
