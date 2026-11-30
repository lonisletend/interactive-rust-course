use std::fmt;
use std::mem::size_of;
use std::ops::Deref;

trait Shape {
    fn name(&self) -> &'static str;
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

impl Shape for Circle {
    fn name(&self) -> &'static str {
        "Circle"
    }

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

struct Rect {
    width: f64,
    height: f64,
}

impl Shape for Rect {
    fn name(&self) -> &'static str {
        "Rect"
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// 静态分发：编译期单态化，零虚表开销
fn print_area_static(shape: &impl Shape) {
    println!("[static]  {} area = {:.2}", shape.name(), shape.area());
}

/// 动态分发：接收异构切片 `&[Box<dyn Shape>]`
fn total_area_dynamic(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// 常用标准库 Trait：From / Display / AsRef / Deref
#[derive(Debug, Clone)]
struct Endpoint {
    host: String,
    port: u16,
}

impl From<(&str, u16)> for Endpoint {
    fn from((host, port): (&str, u16)) -> Self {
        Self {
            host: host.to_string(),
            port,
        }
    }
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.host, self.port)
    }
}

/// AsRef<str> 让函数同时优雅接收 &str、String、Box<str> 等
fn greet_target(target: impl AsRef<str>) {
    println!("Connecting to {} ...", target.as_ref());
}

/// Newtype + Deref：透明暴露底层 &str 方法
struct LowerName(String);

impl LowerName {
    fn new(raw: impl AsRef<str>) -> Self {
        Self(raw.as_ref().to_ascii_lowercase())
    }
}

impl Deref for LowerName {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// [反例 1] 取消注释观察 E0038（含泛型方法的 Trait 不具备 dyn-compatibility）:
// trait NotDynCompatible {
//     fn inspect<T: fmt::Debug>(&self, val: T);
// }
// fn take_bad_dyn(_x: &dyn NotDynCompatible) {}

// [反例 2] 取消注释观察 E0308（-> impl Trait 只能返回单一具体类型）:
// fn make_shape(is_circle: bool) -> impl Shape {
//     if is_circle {
//         Circle { radius: 2.0 }
//     } else {
//         Rect { width: 3.0, height: 4.0 }
//     }
// }

fn main() {
    println!("--- 1. 静态分发 vs 动态分发与胖指针大小 ---");
    println!(
        "size_of::<&Circle>() = {} bytes, size_of::<&dyn Shape>() = {} bytes",
        size_of::<&Circle>(),
        size_of::<&dyn Shape>()
    );

    let c = Circle { radius: 3.0 };
    let r = Rect {
        width: 4.0,
        height: 5.0,
    };
    print_area_static(&c);
    print_area_static(&r);

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(c), Box::new(r)];
    println!("[dynamic] total area = {:.2}", total_area_dynamic(&shapes));

    println!("\n--- 2. From / Into / Display ---");
    let ep: Endpoint = ("127.0.0.1", 8080).into();
    println!("Endpoint Display = {ep}");

    println!("\n--- 3. AsRef<str> 与 Deref 强制转换 ---");
    let owned = String::from("db.internal:5432");
    greet_target("cache.local:6379");
    greet_target(&owned);

    let name = LowerName::new("RustLang");
    // 借助 Deref<Target = str>，可直接调用 &str 的方法，且可传给 &str 参数
    println!("LowerName = {}, starts_with(\"rust\") = {}", &*name, name.starts_with("rust"));
}
