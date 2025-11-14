// Rust 集合学习模块
// 学习 Vector、HashMap 和 String 的使用

use std::collections::HashMap;

fn main() {
    println!("=== Rust 集合学习 ===\n");

    vector_demo();
    string_demo();
    hashmap_demo();
}

/// Vector 演示
fn vector_demo() {
    println!("1. Vector（动态数组）");
    println!("-----------------");

    // 创建 vector
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("创建并添加元素: {:?}", v);

    // 使用 vec! 宏
    let v2 = vec![1, 2, 3, 4, 5];
    println!("使用 vec! 宏: {:?}", v2);

    // 访问元素
    let third = &v2[2];
    println!("第三个元素（索引）: {}", third);

    match v2.get(2) {
        Some(third) => println!("第三个元素（get）: {}", third),
        None => println!("没有第三个元素"),
    }

    // 遍历
    print!("遍历不可变: ");
    for i in &v2 {
        print!("{} ", i);
    }
    println!();

    // 可变遍历
    let mut v3 = vec![1, 2, 3];
    for i in &mut v3 {
        *i += 10;
    }
    println!("遍历可变后: {:?}", v3);

    // 存储不同类型（使用枚举）
    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    println!("不同类型的 vector: {:?}\n", row);
}

/// String 演示
fn string_demo() {
    println!("2. String（字符串）");
    println!("-----------------");

    // 创建字符串
    let mut s = String::new();
    s.push_str("hello");
    println!("新字符串: {}", s);

    let s1 = "initial contents".to_string();
    let s2 = String::from("initial contents");
    println!("s1: {}, s2: {}", s1, s2);

    // 更新字符串
    let mut s3 = String::from("foo");
    s3.push_str("bar");
    s3.push('!');
    println!("追加后: {}", s3);

    // 拼接字符串
    let s4 = String::from("Hello, ");
    let s5 = String::from("world!");
    let s6 = s4 + &s5; // s4 被移动，不能再使用
    println!("拼接: {}", s6);

    // 使用 format! 宏
    let s7 = String::from("tic");
    let s8 = String::from("tac");
    let s9 = String::from("toe");
    let s10 = format!("{}-{}-{}", s7, s8, s9);
    println!("format!: {}", s10);

    // 索引（Rust 不支持字符串索引）
    let hello = String::from("你好");
    // let h = hello[0]; // 错误！
    let h = &hello[0..3]; // 切片（注意 UTF-8 编码）
    println!("字符串切片: {}", h);

    // 遍历字符串
    print!("字符遍历: ");
    for c in "नमस्ते".chars() {
        print!("{} ", c);
    }
    println!();

    print!("字节遍历: ");
    for b in "नमस्ते".bytes() {
        print!("{} ", b);
    }
    println!("\n");
}

/// HashMap 演示
fn hashmap_demo() {
    println!("3. HashMap（哈希映射）");
    println!("-----------------");

    // 创建 HashMap
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("HashMap: {:?}", scores);

    // 使用 collect 创建
    let teams = vec![String::from("Blue"), String::from("Yellow")];
    let initial_scores = vec![10, 50];
    let scores2: HashMap<_, _> = teams.iter().zip(initial_scores.iter()).collect();
    println!("使用 collect: {:?}", scores2);

    // 访问值
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);
    match score {
        Some(s) => println!("{} 队的分数: {}", team_name, s),
        None => println!("队伍不存在"),
    }

    // 遍历
    println!("遍历 HashMap:");
    for (key, value) in &scores {
        println!("  {}: {}", key, value);
    }

    // 更新值
    scores.insert(String::from("Blue"), 25); // 覆盖
    println!("覆盖后: {:?}", scores);

    // 只在键不存在时插入
    scores.entry(String::from("Red")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(100); // 不会插入
    println!("使用 entry: {:?}", scores);

    // 基于旧值更新
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("词频统计: {:?}\n", map);
}

// 练习题：
// 1. 给定一个整数列表，使用 vector 返回中位数和众数
// 2. 将字符串转换为 Pig Latin
// 3. 使用 HashMap 创建一个简单的员工-部门管理系统

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_basics() {
        let v = vec![1, 2, 3];
        assert_eq!(v.len(), 3);
        assert_eq!(v[0], 1);
    }

    #[test]
    fn test_string_concat() {
        let s1 = String::from("Hello, ");
        let s2 = String::from("world!");
        let s3 = format!("{}{}", s1, s2);
        assert_eq!(s3, "Hello, world!");
    }

    #[test]
    fn test_hashmap_insert() {
        let mut map = HashMap::new();
        map.insert("key", "value");
        assert_eq!(map.get("key"), Some(&"value"));
        assert_eq!(map.get("nonexistent"), None);
    }
}
