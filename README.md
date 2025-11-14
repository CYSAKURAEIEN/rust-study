# Rust 学习项目

这是一个系统化的 Rust 编程语言学习项目，涵盖从基础到高级的各个主题。

## 项目结构

本项目使用 Cargo workspace 组织，包含以下学习模块：

```
rust-study/
├── basics/              # 01. 基础语法
├── ownership/           # 02. 所有权和借用
├── structs-enums/       # 03. 结构体和枚举
├── error-handling/      # 04. 错误处理
├── collections/         # 05. 集合类型
├── generics-traits/     # 06. 泛型和 Trait
├── lifetimes/           # 07. 生命周期
├── smart-pointers/      # 08. 智能指针
└── concurrency/         # 09. 并发编程
```

## 学习路径

### 1. 基础语法 (basics)
- 变量和可变性
- 数据类型（整数、浮点、布尔、字符）
- 元组和数组
- 函数定义和调用
- 控制流（if、loop、while、for）
- 注释和文档

**运行**: `cargo run -p basics`

### 2. 所有权系统 (ownership)
- 所有权规则
- 移动语义 (Move)
- 克隆 (Clone)
- 引用和借用
- 可变引用
- 切片 (Slice)

**运行**: `cargo run -p ownership`

### 3. 结构体和枚举 (structs-enums)
- 定义和使用结构体
- 元组结构体
- 方法和关联函数
- 枚举定义
- Option 枚举
- Match 表达式
- if let 语法

**运行**: `cargo run -p structs-enums`

### 4. 错误处理 (error-handling)
- panic! 宏
- Result 枚举
- 传播错误
- ? 运算符
- 自定义错误类型

**运行**: `cargo run -p error-handling`

### 5. 集合类型 (collections)
- Vector（动态数组）
- String（字符串）
- HashMap（哈希映射）
- 常用操作和方法

**运行**: `cargo run -p collections`

### 6. 泛型和 Trait (generics-traits)
- 泛型函数
- 泛型结构体
- Trait 定义和实现
- Trait Bound
- 默认实现

**运行**: `cargo run -p generics-traits`

### 7. 生命周期 (lifetimes)
- 生命周期注解
- 函数中的生命周期
- 结构体中的生命周期
- 生命周期省略规则

**运行**: `cargo run -p lifetimes`

### 8. 智能指针 (smart-pointers)
- Box<T> - 堆分配
- Rc<T> - 引用计数
- RefCell<T> - 内部可变性
- 循环引用和内存泄漏

**运行**: `cargo run -p smart-pointers`

### 9. 并发编程 (concurrency)
- 线程创建和使用
- 消息传递（通道）
- 共享状态（Mutex）
- Arc - 原子引用计数
- Send 和 Sync trait

**运行**: `cargo run -p concurrency`

## 快速开始

### 前置要求
- Rust 1.70 或更高版本
- Cargo（随 Rust 一起安装）

### 安装 Rust
如果还没有安装 Rust，请访问 [rustup.rs](https://rustup.rs/) 并按照说明安装。

### 运行项目

1. 克隆此仓库
```bash
git clone <repository-url>
cd rust-study
```

2. 构建所有模块
```bash
cargo build
```

3. 运行特定模块
```bash
# 运行基础语法模块
cargo run -p basics

# 运行所有权模块
cargo run -p ownership

# 以此类推...
```

4. 运行测试
```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test -p basics
```

## 学习建议

1. **按顺序学习**：建议按照模块编号顺序学习，因为后面的内容会依赖前面的知识。

2. **动手实践**：每个模块都包含可运行的示例代码，建议运行并修改代码以加深理解。

3. **完成练习**：每个模块的代码中都包含练习题注释，尝试完成这些练习。

4. **阅读测试**：查看测试代码可以帮助理解功能的正确用法。

5. **阅读文档**：使用 `cargo doc --open` 生成并查看项目文档。

## 学习资源

- [Rust 官方文档](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings 练习](https://github.com/rust-lang/rustlings)
- [Rust 标准库文档](https://doc.rust-lang.org/std/)

## 贡献

欢迎提交 Issue 和 Pull Request 来改进这个学习项目！

## 许可

MIT License