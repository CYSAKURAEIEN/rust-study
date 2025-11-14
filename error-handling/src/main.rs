// Rust 错误处理学习模块
// 学习如何使用 panic! 和 Result<T, E> 处理错误

use std::fs::File;
use std::io::{self, Read, ErrorKind};

fn main() {
    println!("=== Rust 错误处理学习 ===\n");

    // 1. panic! 宏
    panic_demo();

    // 2. Result 枚举
    result_demo();

    // 3. 传播错误
    propagating_errors();

    // 4. ? 运算符
    question_mark_operator();

    // 5. 自定义错误类型
    custom_errors();
}

/// panic! 宏演示
fn panic_demo() {
    println!("1. panic! 宏");
    println!("-----------------");
    println!("panic! 会立即终止程序并展开栈");
    println!("取消下面的注释查看 panic:\n");

    // panic!("程序崩溃了！");

    // 可恢复的越界访问
    let v = vec![1, 2, 3];
    // let val = v[99]; // 会 panic

    // 使用 get 方法避免 panic
    match v.get(99) {
        Some(val) => println!("值: {}", val),
        None => println!("索引越界（安全处理）\n"),
    }
}

/// Result 枚举演示
fn result_demo() {
    println!("2. Result 枚举");
    println!("-----------------");

    // Result<T, E> 是一个枚举：Ok(T) 或 Err(E)
    let result = divide(10.0, 2.0);
    match result {
        Ok(val) => println!("10.0 / 2.0 = {}", val),
        Err(e) => println!("错误: {}", e),
    }

    let result = divide(10.0, 0.0);
    match result {
        Ok(val) => println!("10.0 / 0.0 = {}", val),
        Err(e) => println!("错误: {}", e),
    }

    // 使用 unwrap 和 expect
    let good = divide(8.0, 2.0).unwrap();
    println!("使用 unwrap: {}", good);

    let also_good = divide(6.0, 3.0).expect("除法失败");
    println!("使用 expect: {}", also_good);

    // unwrap_or 和 unwrap_or_else
    let bad = divide(10.0, 0.0).unwrap_or(0.0);
    println!("使用 unwrap_or: {}", bad);

    let also_bad = divide(10.0, 0.0).unwrap_or_else(|e| {
        println!("计算默认值，错误: {}", e);
        -1.0
    });
    println!("使用 unwrap_or_else: {}\n", also_bad);
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("除数不能为零"))
    } else {
        Ok(a / b)
    }
}

/// 传播错误演示
fn propagating_errors() {
    println!("3. 传播错误");
    println!("-----------------");

    match read_username_from_file() {
        Ok(name) => println!("用户名: {}", name),
        Err(e) => println!("读取失败: {}", e),
    }
    println!();
}

fn read_username_from_file() -> Result<String, io::Error> {
    let file_result = File::open("username.txt");

    let mut file = match file_result {
        Ok(file) => file,
        Err(e) => return Err(e), // 传播错误
    };

    let mut username = String::new();

    match file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e), // 传播错误
    }
}

/// ? 运算符演示
fn question_mark_operator() {
    println!("4. ? 运算符");
    println!("-----------------");
    println!("? 运算符是传播错误的简写");

    match read_username_from_file_short() {
        Ok(name) => println!("用户名: {}", name),
        Err(e) => println!("读取失败: {}", e),
    }

    // 创建测试文件
    use std::fs;
    let _ = fs::write("test.txt", "Hello, Rust!");

    match read_file_content("test.txt") {
        Ok(content) => println!("文件内容: {}", content),
        Err(e) => println!("错误: {}", e),
    }

    println!();
}

fn read_username_from_file_short() -> Result<String, io::Error> {
    let mut file = File::open("username.txt")?; // ? 自动传播错误
    let mut username = String::new();
    file.read_to_string(&mut username)?;
    Ok(username)
}

// 更短的版本
fn read_file_content(filename: &str) -> Result<String, io::Error> {
    let mut content = String::new();
    File::open(filename)?.read_to_string(&mut content)?;
    Ok(content)
}

/// 自定义错误类型演示
fn custom_errors() {
    println!("5. 自定义错误类型");
    println!("-----------------");

    match parse_age("25") {
        Ok(age) => println!("年龄: {}", age),
        Err(e) => println!("错误: {}", e),
    }

    match parse_age("-5") {
        Ok(age) => println!("年龄: {}", age),
        Err(e) => println!("错误: {}", e),
    }

    match parse_age("abc") {
        Ok(age) => println!("年龄: {}", age),
        Err(e) => println!("错误: {}", e),
    }

    println!();
}

#[derive(Debug)]
enum AgeError {
    InvalidInput(String),
    NegativeAge,
    TooOld,
}

impl std::fmt::Display for AgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AgeError::InvalidInput(s) => write!(f, "无效输入: {}", s),
            AgeError::NegativeAge => write!(f, "年龄不能为负数"),
            AgeError::TooOld => write!(f, "年龄超出合理范围"),
        }
    }
}

impl std::error::Error for AgeError {}

fn parse_age(input: &str) -> Result<u32, AgeError> {
    let age: u32 = input
        .parse()
        .map_err(|_| AgeError::InvalidInput(input.to_string()))?;

    if age == 0 || (input.starts_with('-')) {
        return Err(AgeError::NegativeAge);
    }

    if age > 150 {
        return Err(AgeError::TooOld);
    }

    Ok(age)
}

// 练习题：
// 1. 实现一个函数，读取文件并返回行数，使用 ? 运算符处理错误
// 2. 创建一个自定义错误类型来表示配置文件解析错误
// 3. 实现一个函数链，每个函数都可能失败，使用 ? 运算符传播错误

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divide() {
        assert_eq!(divide(10.0, 2.0).unwrap(), 5.0);
        assert!(divide(10.0, 0.0).is_err());
    }

    #[test]
    fn test_parse_age() {
        assert_eq!(parse_age("25").unwrap(), 25);
        assert!(parse_age("-5").is_err());
        assert!(parse_age("abc").is_err());
        assert!(parse_age("200").is_err());
    }
}
