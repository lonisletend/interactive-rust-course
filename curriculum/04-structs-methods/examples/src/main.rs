#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Milliseconds(u64);

#[derive(Debug, Clone, PartialEq, Eq)]
struct HttpClientConfig {
    base_url: String,
    timeout: Milliseconds,
    retries: u8,
}

struct HttpClientConfigBuilder {
    base_url: String,
    timeout: Milliseconds,
    retries: u8,
}

impl HttpClientConfig {
    fn builder(base_url: &str) -> HttpClientConfigBuilder {
        HttpClientConfigBuilder {
            base_url: base_url.to_string(),
            timeout: Milliseconds(3_000),
            retries: 2,
        }
    }

    fn base_url(&self) -> &str {
        &self.base_url
    }
}

impl HttpClientConfigBuilder {
    fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout = Milliseconds(ms);
        self
    }

    fn retries(mut self, retries: u8) -> Self {
        self.retries = retries;
        self
    }

    fn build(self) -> HttpClientConfig {
        HttpClientConfig {
            base_url: self.base_url,
            timeout: self.timeout,
            retries: self.retries,
        }
    }
}

fn main() {
    // 1. 消费式 Builder 链式构建
    let cfg = HttpClientConfig::builder("https://api.example.com")
        .timeout_ms(5_000)
        .retries(3)
        .build();
    println!("cfg = {cfg:?}, url = {}", cfg.base_url());

    // 2. 结构体更新语法：覆盖了非 Copy 的 base_url，剩余字段全是 Copy -> cfg 仍然有效！
    let staging = HttpClientConfig {
        base_url: String::from("https://staging.example.com"),
        ..cfg
    };
    println!("staging = {staging:?}");
    println!("cfg 依然完整可用: {}", cfg.base_url());

    // [反例] 如果不覆盖 base_url，..staging 会把 staging.base_url 移走，之后不能再打印 staging:
    // let moved = HttpClientConfig { retries: 0, ..staging };
    // println!("{moved:?} / {staging:?}");
}
