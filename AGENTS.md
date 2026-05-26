# AGENTS.md

本文件面向在当前仓库中协作的智能编码代理。
目标是让代理先理解项目现状，再以最小、可验证的方式完成改动。

## 1. 项目概览

- 项目类型：Rust library crate
- 包名：`commander-rust`
- Rust edition：`2024`
- 当前依赖：`Cargo.toml` 中尚未声明第三方依赖
- 当前代码规模较小，仍应按照可扩展的 crate 结构来维护

## 2. 当前项目结构

仓库当前实际结构如下：

```text
.
├── Cargo.toml
├── AGENTS.md
└── src/
    └── lib.rs
```

### 源代码位置

- `src/lib.rs`：当前唯一源码入口，也是库 crate root
- 目前公开 API 只有 `add(left: u64, right: u64) -> u64`

### 测试文件位置

- `src/lib.rs` 内含 `#[cfg(test)]` 单元测试模块
- 当前没有独立的 `tests/` 集成测试目录
- 当前没有 `benches/` 基准测试目录

### 资源文件位置

- 当前仓库没有 `assets/`、`fixtures/`、`examples/`、`docs/` 等资源目录
- 后续新增测试夹具优先放在 `tests/fixtures/`，示例程序优先放在 `examples/`

### 后续扩展时的推荐组织方式

- 小型功能继续保留在 `src/lib.rs`，功能增多后再按领域拆分到 `src/<module>.rs`
- 多子模块可使用 `src/<module>/mod.rs` 或 Rust 2024 对应目录结构
- 集成测试放在 `tests/*.rs`，示例放在 `examples/*.rs`，基准放在 `benches/*.rs`

## 3. 常用构建 / 检查 / 测试命令

以下命令已基于当前仓库验证可用。

### 基础命令

- 构建库：`cargo build`
- 运行全部测试：`cargo test`
- 检查格式：`cargo fmt --check`
- 自动格式化：`cargo fmt`
- 静态检查：`cargo clippy --all-targets --all-features -- -D warnings`
- 快速类型检查：`cargo check`

### 运行单个测试

当前测试定义在 `src/lib.rs` 的 `tests::it_works`。

- 按测试名模糊匹配：`cargo test it_works`
- 精确运行单个单元测试：`cargo test tests::it_works -- --exact`
- 显示测试输出：`cargo test tests::it_works -- --exact --nocapture`

如果后续新增集成测试文件，例如 `tests/parser.rs`：

- 运行某个集成测试文件：`cargo test --test parser`
- 运行该文件中的单个测试：`cargo test --test parser case_name -- --exact`

### 文档测试

- 运行文档测试：`cargo test --doc`

### 代理执行建议顺序

对 Rust 代码做出改动后，优先按下面顺序验证：

1. `cargo fmt --check`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo test`

如果只是文档变更，可不强制运行上述全部命令；但若修改了公开 API、类型签名或错误处理逻辑，应至少运行 `cargo test`。

## 4. 代码风格与协作规则

### 总原则

- 先理解现有结构，再做最小正确修改
- 优先维持简单 crate 结构，不要过早拆分抽象
- 标准库能解决就不要引入新依赖
- 不要顺手重构无关代码，除非它阻碍当前任务

### Imports

- 优先使用显式 `use`，避免大范围 `*` 导入；测试模块内可使用 `use super::*;`
- 导入顺序遵循 `rustfmt` 默认规则，只导入实际使用的符号

### 格式化

- 统一交给 `rustfmt`，不要手工对齐列宽
- 提交前确保 `cargo fmt --check` 通过
- 保持 ASCII 为默认字符集，除非文件已有明确的非 ASCII 约定

### 类型与 API 设计

- 优先选择清晰、具体的类型，而不是过早泛型化
- 公开 API 需要稳定、易懂；仅在有明确复用价值时再抽象
- 能借用就不要复制；新公开函数补最小必要文档

### 命名

- 模块、函数、变量使用 `snake_case`；类型、trait、enum variant 使用 `CamelCase`
- 常量使用 `SCREAMING_SNAKE_CASE`
- 测试名应描述行为或预期，例如 `returns_sum_for_positive_numbers`
- 避免 `data`、`util`、`helper` 这类语义空泛的命名

### 错误处理

- 不要在库代码中用 `panic!` 处理可恢复错误；优先返回 `Result<T, E>`
- 复杂流程要提供可读错误信息；若引入自定义错误，优先使用表达业务语义的错误枚举
- 测试代码可使用 `expect(...)`，但错误信息要说明失败上下文

### 测试约定

- 新增逻辑时优先补单元测试，尤其是纯函数和边界条件
- 公共 API 跨模块交互明显时，再补集成测试
- 修复 bug 时优先先补复现测试，并覆盖正常路径、边界输入和失败路径

### 文档与注释

- 注释只解释“为什么”或不直观的约束，不解释显而易见的步骤
- 对外暴露的复杂行为优先写 doc comment，并保持注释与实现同步

### 依赖与 Cargo 约定

- 新增依赖前先确认标准库无法满足需求
- 新依赖应选择社区主流、维护活跃、API 稳定的 crate
- 若新增 feature，请在 `Cargo.toml` 中保持命名清晰并说明用途

### 变更边界

- 不要修改与任务无关的文件布局或命名
- 不要无理由升级 edition、依赖版本或工具链要求
- 若发现仓库已有未完成改动，应避免覆盖或回退它们

## 5. 现有规则文件整合结果

已检查以下位置：

- `.cursor/rules/`
- `.cursorrules`
- `.github/copilot-instructions.md`
- `CLAUDE.md`

当前仓库中未发现上述文件，因此本 `AGENTS.md` 仅基于仓库实际内容与 Rust 常规协作方式整理。

## 6. 代理工作建议

- 先读取 `Cargo.toml` 与目标源码文件，再决定是否需要拆模块
- 先写或补测试，再修改实现，尤其是在修 bug 时
- 优先提交小而完整的变更，避免把重构和功能修改混在一起
- 完成后至少说明：改了什么、为什么这样改、跑了哪些验证命令
