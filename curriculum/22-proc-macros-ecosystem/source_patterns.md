# 第 22 课真实项目源码精读指南

## 检索目标（用于关联的本地 Rust 仓库）

在关联仓库中寻找过程宏的使用与实现范例：
1. 带有丰富 `#[serde(...)]` 属性的 DTO、配置文件或协议消息（`rename_all`、`tag`、`default`、`flatten`、`deserialize_with`、`try_from`）。
2. 其他高频生态过程宏：`#[derive(thiserror::Error)]`、`#[derive(clap::Parser)]`、`#[tokio::main]`、`#[tracing::instrument]`。
3. 若仓库是 workspace 且含 `*-macros` / `*-derive` 子 crate，观察 `Cargo.toml` 中的 `proc-macro = true` 以及 `syn::parse_macro_input!` + `quote!` 的经典入口骨架。

## 推荐 `rg` 检索模式

```bash
rg -n "#\[serde\(" --type rust
rg -n "proc-macro\s*=\s*true" --glob "Cargo.toml"
rg -n "#\[proc_macro" --type rust
```

## 黑盒降噪提示

- 如果看到非常复杂的 `syn` AST 遍历或泛型 `split_for_impl()` 处理代码，本课不必深究每一处边界处理，重点抓住三步主线：**`parse_macro_input!` 解析输入 -> 提取字段/属性元数据 -> `quote!` 拼接输出并 `.into()` 转回 `proc_macro::TokenStream`**。

## 兜底赏析片段（未关联仓库或无匹配时使用）

**来源：经典 `proc-macro` Derive 骨架（`syn` + `quote` 标准三步范式）**

```rust
// 注意：真实过程宏必须位于 [lib] proc-macro = true 的独立 crate 中
use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(TypeName)]
pub fn derive_type_name(input: TokenStream) -> TokenStream {
    // 1. 解析：将编译器传入的 TokenStream 解析为 AST（DeriveInput）
    let input = parse_macro_input!(input as DeriveInput);
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // 2. 生成：用 quote! 模板拼接新的 Rust 代码
    let expanded = quote! {
        impl #impl_generics TypeName for #ident #ty_generics #where_clause {
            fn type_name() -> &'static str {
                stringify!(#ident)
            }
        }
    };

    // 3. 返回：转回 proc_macro::TokenStream 交还给 rustc 编译与类型检查
    TokenStream::from(expanded)
}
```

**解读要点**：
- 无论 `serde_derive` 还是 `thiserror`，底层的入口结构都和上面这 20 行完全一致：**Parse -> Transform -> Quote**。
- `split_for_impl()` 是 `syn` 处理带泛型参数和 `where` 约束结构体时的标准习惯用法，保证派生出来的 `impl` 块能正确支持泛型类型。
