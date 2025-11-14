// Rust 结构体和枚举学习模块
// 学习如何使用结构体和枚举来组织相关数据

fn main() {
    println!("=== Rust 结构体和枚举学习 ===\n");

    // 1. 定义和使用结构体
    struct_basics();

    // 2. 元组结构体
    tuple_structs();

    // 3. 方法和关联函数
    methods_demo();

    // 4. 枚举
    enums_demo();

    // 5. Option 枚举
    option_demo();

    // 6. Match 表达式
    match_demo();

    // 7. if let 语法
    if_let_demo();
}

// 定义一个用户结构体
#[derive(Debug, Clone)]
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

/// 结构体基础
fn struct_basics() {
    println!("1. 结构体基础");
    println!("-----------------");

    // 创建结构体实例
    let user1 = User {
        email: String::from("user@example.com"),
        username: String::from("someuser"),
        active: true,
        sign_in_count: 1,
    };

    println!("用户: {}", user1.username);
    println!("邮箱: {}", user1.email);

    // 可变结构体
    let mut user2 = User {
        email: String::from("another@example.com"),
        username: String::from("anotherusername"),
        active: true,
        sign_in_count: 1,
    };

    user2.email = String::from("newemail@example.com");
    println!("更新后的邮箱: {}", user2.email);

    // 使用结构体更新语法
    let user3 = User {
        email: String::from("third@example.com"),
        username: String::from("thirduser"),
        ..user1.clone()
    };

    println!("user3: {:?}\n", user3);
}

// 元组结构体
#[derive(Debug)]
struct Color(i32, i32, i32);

#[derive(Debug)]
struct Point(i32, i32, i32);

/// 元组结构体演示
fn tuple_structs() {
    println!("2. 元组结构体");
    println!("-----------------");

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    println!("黑色: {:?}", black);
    println!("原点: {:?}", origin);
    println!("访问元素: black.0 = {}\n", black.0);
}

// 带方法的矩形结构体
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // 方法（第一个参数是 self）
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    // 关联函数（不接收 self）
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }

    // 可变方法
    fn double(&mut self) {
        self.width *= 2;
        self.height *= 2;
    }
}

/// 方法和关联函数演示
fn methods_demo() {
    println!("3. 方法和关联函数");
    println!("-----------------");

    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("矩形: {:?}", rect1);
    println!("面积: {}", rect1.area());

    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };

    println!("rect1 能容纳 rect2 吗? {}", rect1.can_hold(&rect2));

    // 使用关联函数
    let square = Rectangle::square(25);
    println!("正方形: {:?}", square);
    println!("正方形面积: {}\n", square.area());
}

// 枚举定义
#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("退出消息"),
            Message::Move { x, y } => println!("移动到 ({}, {})", x, y),
            Message::Write(text) => println!("写入: {}", text),
            Message::ChangeColor(r, g, b) => println!("改变颜色为 RGB({}, {}, {})", r, g, b),
        }
    }
}

/// 枚举演示
fn enums_demo() {
    println!("4. 枚举");
    println!("-----------------");

    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    println!("IP 类型: {:?} 和 {:?}", four, six);

    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
    println!("IP 地址: {:?} 和 {:?}", home, loopback);

    let messages = vec![
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("Hello")),
        Message::ChangeColor(255, 0, 0),
    ];

    for msg in messages {
        msg.call();
    }
    println!();
}

/// Option 枚举演示
fn option_demo() {
    println!("5. Option 枚举");
    println!("-----------------");

    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;

    println!("Some number: {:?}", some_number);
    println!("Some string: {:?}", some_string);
    println!("Absent number: {:?}", absent_number);

    // 使用 Option
    let x = Some(5);
    let y = Some(10);

    match x {
        Some(val) => println!("x 有值: {}", val),
        None => println!("x 没有值"),
    }

    // Option 的常用方法
    println!("x.is_some(): {}", x.is_some());
    println!("absent_number.is_none(): {}", absent_number.is_none());
    println!("x.unwrap(): {}", x.unwrap());
    println!("absent_number.unwrap_or(0): {}\n", absent_number.unwrap_or(0));
}

/// Match 表达式演示
fn match_demo() {
    println!("6. Match 表达式");
    println!("-----------------");

    let number = Some(7);

    match number {
        Some(1) => println!("一"),
        Some(2) => println!("二"),
        Some(3) => println!("三"),
        Some(n) if n < 10 => println!("小于 10 的数: {}", n),
        Some(n) => println!("大数: {}", n),
        None => println!("没有值"),
    }

    // Match 与枚举
    let coin = Coin::Quarter(UsState::Alaska);
    println!("硬币价值: {} 美分", value_in_cents(&coin));

    // _ 通配符
    let some_value = 0u8;
    match some_value {
        1 => println!("一"),
        3 => println!("三"),
        5 => println!("五"),
        _ => println!("其他"),
    }
    println!();
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("来自 {:?} 州的 25 美分硬币!", state);
            25
        }
    }
}

/// if let 语法演示
fn if_let_demo() {
    println!("7. if let 简洁控制流");
    println!("-----------------");

    let some_value = Some(3);

    // 使用 match
    match some_value {
        Some(3) => println!("match: 三"),
        _ => (),
    }

    // 使用 if let（更简洁）
    if let Some(3) = some_value {
        println!("if let: 三");
    }

    let coin = Coin::Quarter(UsState::Alabama);
    let mut count = 0;

    if let Coin::Quarter(state) = coin {
        println!("来自 {:?} 州的 25 美分硬币!", state);
    } else {
        count += 1;
    }

    println!("非 25 美分硬币数量: {}\n", count);
}

// 练习题：
// 1. 创建一个 Shape 枚举，包含 Circle、Rectangle 和 Triangle 变体，每个包含计算面积所需的数据
// 2. 为 Shape 实现计算面积的方法
// 3. 创建一个 Result<T, E> 类型的函数，处理可能失败的操作

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle_area() {
        let rect = Rectangle {
            width: 10,
            height: 5,
        };
        assert_eq!(rect.area(), 50);
    }

    #[test]
    fn test_rectangle_can_hold() {
        let rect1 = Rectangle {
            width: 30,
            height: 50,
        };
        let rect2 = Rectangle {
            width: 10,
            height: 40,
        };
        assert!(rect1.can_hold(&rect2));
        assert!(!rect2.can_hold(&rect1));
    }

    #[test]
    fn test_square() {
        let square = Rectangle::square(10);
        assert_eq!(square.width, 10);
        assert_eq!(square.height, 10);
        assert_eq!(square.area(), 100);
    }
}
