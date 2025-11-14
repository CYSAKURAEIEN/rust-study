// Rust 基础语法学习模块
// 本模块涵盖：变量、数据类型、函数、控制流等基础概念

fn main() {
    println!("=== Rust 基础语法学习 ===\n");

    // 1. 变量和可变性
    variables_and_mutability();

    // 2. 数据类型
    data_types();

    // 3. 函数
    functions_demo();

    // 4. 控制流
    control_flow();

    // 5. 注释和文档
    comments_demo();
}

/// 演示变量和可变性
fn variables_and_mutability() {
    println!("1. 变量和可变性");
    println!("-----------------");

    // 不可变变量（默认）
    let x = 5;
    println!("不可变变量 x = {}", x);

    // 可变变量
    let mut y = 10;
    println!("可变变量初始值 y = {}", y);
    y = 20;
    println!("修改后 y = {}", y);

    // 常量
    const MAX_POINTS: u32 = 100_000;
    println!("常量 MAX_POINTS = {}", MAX_POINTS);

    // 变量遮蔽（Shadowing）
    let z = 5;
    let z = z + 1;
    let z = z * 2;
    println!("使用遮蔽后 z = {}", z);

    // 类型转换的遮蔽
    let spaces = "   ";
    let spaces = spaces.len();
    println!("空格数量 = {}\n", spaces);
}

/// 演示数据类型
fn data_types() {
    println!("2. 数据类型");
    println!("-----------------");

    // 整数类型
    let decimal = 98_222;
    let hex = 0xff;
    let octal = 0o77;
    let binary = 0b1111_0000;
    let byte = b'A';

    println!("十进制: {}", decimal);
    println!("十六进制: {}", hex);
    println!("八进制: {}", octal);
    println!("二进制: {}", binary);
    println!("字节: {}", byte);

    // 浮点类型
    let f1 = 2.0; // f64（默认）
    let f2: f32 = 3.0; // f32
    println!("f64: {}, f32: {}", f1, f2);

    // 布尔类型
    let t = true;
    let f: bool = false;
    println!("布尔值: {} 和 {}", t, f);

    // 字符类型
    let c = 'z';
    let emoji = '😻';
    println!("字符: {}, Emoji: {}", c, emoji);

    // 元组
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup; // 解构
    println!("元组解构: ({}, {}, {})", x, y, z);
    println!("元组索引访问: {}", tup.0);

    // 数组
    let arr = [1, 2, 3, 4, 5];
    let arr2: [i32; 3] = [1, 2, 3];
    let arr3 = [3; 5]; // [3, 3, 3, 3, 3]
    println!("数组: {:?}", arr);
    println!("数组类型注解: {:?}", arr2);
    println!("数组初始化: {:?}\n", arr3);
}

/// 演示函数
fn functions_demo() {
    println!("3. 函数");
    println!("-----------------");

    print_number(42);

    let sum = add(5, 3);
    println!("5 + 3 = {}", sum);

    let result = complex_function(10);
    println!("复杂函数结果: {}", result);

    // 表达式
    let y = {
        let x = 3;
        x + 1 // 注意：没有分号，这是表达式
    };
    println!("表达式的值: {}\n", y);
}

fn print_number(x: i32) {
    println!("数字是: {}", x);
}

fn add(a: i32, b: i32) -> i32 {
    a + b // 返回表达式
}

fn complex_function(x: i32) -> i32 {
    let result = {
        let doubled = x * 2;
        doubled + 10
    };
    result
}

/// 演示控制流
fn control_flow() {
    println!("4. 控制流");
    println!("-----------------");

    // if 表达式
    let number = 6;
    if number % 2 == 0 {
        println!("{} 是偶数", number);
    } else {
        println!("{} 是奇数", number);
    }

    // if 在 let 语句中
    let condition = true;
    let value = if condition { 5 } else { 6 };
    println!("条件值: {}", value);

    // loop 循环
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("loop 结果: {}", result);

    // while 循环
    let mut countdown = 3;
    while countdown != 0 {
        println!("倒计时: {}!", countdown);
        countdown -= 1;
    }
    println!("发射！");

    // for 循环
    let arr = [10, 20, 30, 40, 50];
    print!("数组元素: ");
    for element in arr.iter() {
        print!("{} ", element);
    }
    println!();

    // Range
    print!("Range (1..4): ");
    for number in 1..4 {
        print!("{} ", number);
    }
    println!();

    // Range (反向)
    print!("反向 Range: ");
    for number in (1..4).rev() {
        print!("{} ", number);
    }
    println!("\n");
}

/// 演示注释
fn comments_demo() {
    println!("5. 注释");
    println!("-----------------");

    // 这是单行注释

    /* 这是
       多行
       注释 */

    println!("查看源代码了解各种注释类型\n");
}

// 练习题：
// 1. 创建一个函数，计算华氏温度到摄氏温度的转换
// 2. 创建一个函数，计算斐波那契数列的第 n 个数
// 3. 使用循环实现一些有趣的模式打印

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_complex_function() {
        assert_eq!(complex_function(5), 20);
        assert_eq!(complex_function(0), 10);
    }
}
