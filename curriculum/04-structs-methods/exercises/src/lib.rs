//! 第 04 课练习：结构体、不变量封装、方法接收者与 Builder 模式
//!
//! 请完成以下任务，完成后运行 `verify_exercise.sh 04` 验证。

/// 任务 1：Newtype 不变量封装 —— 有效端口号（1..=65535，禁止为 0）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port(u16);

impl Port {
    /// 若 `value == 0` 返回 `None`，否则返回 `Some(Port(value))`
    pub fn new(value: u16) -> Option<Self> {
        let _ = value;
        todo!("校验非零端口")
    }

    pub fn value(self) -> u16 {
        let _ = self;
        todo!("返回内部 u16 值")
    }
}

/// 任务 2：有界计数器（字段保持私有，防止外部绕过上限修改）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedCounter {
    value: u32,
    max: u32,
}

impl BoundedCounter {
    /// 创建一个从 0 开始、上限为 `max` 的计数器
    pub fn new(max: u32) -> Self {
        let _ = max;
        todo!("初始化 BoundedCounter")
    }

    pub fn value(&self) -> u32 {
        let _ = self;
        todo!("返回当前计数值")
    }

    /// 尝试自增 1：未达上限时加 1 并返回 `true`；已达上限时保持不变并返回 `false`
    pub fn increment(&mut self) -> bool {
        let _ = self;
        todo!("实现有界自增")
    }

    /// 重置为 0
    pub fn reset(&mut self) {
        let _ = self;
        todo!("重置计数")
    }

    /// 消费自身，返回最终计数值
    pub fn into_value(self) -> u32 {
        let _ = self;
        todo!("消费计数器并返回最终值")
    }
}

/// 任务 3：使用 Builder 模式构建连接池配置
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
    /// 返回默认配置的 Builder：
    /// - `host`: 传入的 host
    /// - `port`: 5432
    /// - `max_size`: 16
    /// - `tls`: false
    pub fn builder(host: &str) -> PoolConfigBuilder {
        let _ = host;
        todo!("创建默认 PoolConfigBuilder")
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
        let _ = (&mut self, port);
        todo!("设置 port 并返回 Self")
    }

    pub fn max_size(mut self, max_size: usize) -> Self {
        let _ = (&mut self, max_size);
        todo!("设置 max_size 并返回 Self")
    }

    pub fn tls(mut self, enabled: bool) -> Self {
        let _ = (&mut self, enabled);
        todo!("设置 tls 并返回 Self")
    }

    /// 若 `host`（trim 后）为空、或 `port == 0`、或 `max_size == 0`，返回 `None`；
    /// 否则构建 `Some(PoolConfig)`。
    pub fn build(self) -> Option<PoolConfig> {
        let _ = self;
        todo!("校验并构建 PoolConfig")
    }
}
