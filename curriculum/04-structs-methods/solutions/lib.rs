#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port(u16);

impl Port {
    pub fn new(value: u16) -> Option<Self> {
        if value == 0 { None } else { Some(Self(value)) }
    }

    pub fn value(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedCounter {
    value: u32,
    max: u32,
}

impl BoundedCounter {
    pub fn new(max: u32) -> Self {
        Self { value: 0, max }
    }

    pub fn value(&self) -> u32 {
        self.value
    }

    pub fn increment(&mut self) -> bool {
        if self.value < self.max {
            self.value += 1;
            true
        } else {
            false
        }
    }

    pub fn reset(&mut self) {
        self.value = 0;
    }

    pub fn into_value(self) -> u32 {
        self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolConfig {
    host: String,
    port: u16,
    max_size: usize,
    tls: bool,
}

pub struct PoolConfigBuilder {
    host: String,
    port: u16,
    max_size: usize,
    tls: bool,
}

impl PoolConfig {
    pub fn builder(host: &str) -> PoolConfigBuilder {
        PoolConfigBuilder {
            host: host.to_string(),
            port: 5432,
            max_size: 16,
            tls: false,
        }
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn max_size(&self) -> usize {
        self.max_size
    }

    pub fn tls(&self) -> bool {
        self.tls
    }
}

impl PoolConfigBuilder {
    pub fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    pub fn max_size(mut self, max_size: usize) -> Self {
        self.max_size = max_size;
        self
    }

    pub fn tls(mut self, enabled: bool) -> Self {
        self.tls = enabled;
        self
    }

    pub fn build(self) -> Option<PoolConfig> {
        if self.host.trim().is_empty() || self.port == 0 || self.max_size == 0 {
            return None;
        }
        Some(PoolConfig {
            host: self.host,
            port: self.port,
            max_size: self.max_size,
            tls: self.tls,
        })
    }
}
