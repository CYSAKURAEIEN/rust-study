// Rust 所有权系统学习模块
// 所有权是 Rust 最独特和核心的特性

fn main() {
    println!("=== Rust 所有权系统学习 ===\n");

    // 1. 所有权规则
    ownership_rules();

    // 2. 移动（Move）
    move_semantics();

    // 3. 克隆（Clone）
    clone_demo();

    // 4. 引用和借用
    references_and_borrowing();

    // 5. 可变引用
    mutable_references();

    // 6. 切片（Slice）
    slices_demo();
}

/// 所有权规则演示
fn ownership_rules() {
    println!("1. 所有权规则");
    println!("-----------------");
    println!("规则 1: Rust 中每个值都有一个所有者");
    println!("规则 2: 值在任意时刻只能有一个所有者");
    println!("规则 3: 当所有者离开作用域，值将被丢弃\n");

    {
        let s = String::from("hello"); // s 进入作用域
        println!("s = {}", s);
    } // s 离开作用域，被丢弃

    println!("s 已经离开作用域\n");
}

/// 移动语义演示
fn move_semantics() {
    println!("2. 移动语义");
    println!("-----------------");

    // 栈上的数据：复制
    let x = 5;
    let y = x; // x 的值被复制给 y
    println!("x = {}, y = {} (复制)", x, y);

    // 堆上的数据：移动
    let s1 = String::from("hello");
    let s2 = s1; // s1 被移动到 s2
    println!("s2 = {}", s2);
    // println!("s1 = {}", s1); // 错误！s1 已失效

    // 函数调用中的移动
    let s3 = String::from("world");
    takes_ownership(s3);
    // println!("s3 = {}", s3); // 错误！s3 已被移动

    // 返回值的所有权
    let s4 = gives_ownership();
    println!("s4 = {}\n", s4);
}

fn takes_ownership(some_string: String) {
    println!("函数接收了所有权: {}", some_string);
} // some_string 在这里被丢弃

fn gives_ownership() -> String {
    let some_string = String::from("返回的字符串");
    some_string // 所有权被移动到调用者
}

/// 克隆演示
fn clone_demo() {
    println!("3. 克隆（深拷贝）");
    println!("-----------------");

    let s1 = String::from("hello");
    let s2 = s1.clone(); // 深拷贝

    println!("s1 = {}, s2 = {}", s1, s2);
    println!("s1 和 s2 都有效，因为使用了 clone\n");
}

/// 引用和借用演示
fn references_and_borrowing() {
    println!("4. 引用和借用");
    println!("-----------------");

    let s1 = String::from("hello");

    // 不可变引用
    let len = calculate_length(&s1);
    println!("'{}' 的长度是 {}", s1, len);

    // 多个不可变引用
    let r1 = &s1;
    let r2 = &s1;
    println!("r1: {}, r2: {}", r1, r2);
    println!("可以有多个不可变引用\n");
}

fn calculate_length(s: &String) -> usize {
    s.len()
} // s 离开作用域，但因为它只是引用，所以不会丢弃数据

/// 可变引用演示
fn mutable_references() {
    println!("5. 可变引用");
    println!("-----------------");

    let mut s = String::from("hello");

    println!("修改前: {}", s);
    change(&mut s);
    println!("修改后: {}", s);

    // 一次只能有一个可变引用
    let r1 = &mut s;
    r1.push_str("!");
    println!("通过可变引用修改: {}", r1);
    // let r2 = &mut s; // 错误！不能有两个可变引用

    println!();
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

/// 切片演示
fn slices_demo() {
    println!("6. 切片");
    println!("-----------------");

    let s = String::from("hello world");

    // 字符串切片
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("切片: '{}' 和 '{}'", hello, world);

    // 切片语法糖
    let slice1 = &s[..5];  // 等同于 &s[0..5]
    let slice2 = &s[6..];  // 等同于 &s[6..11]
    let slice3 = &s[..];   // 等同于 &s[0..11]
    println!("语法糖: '{}', '{}', '{}'", slice1, slice2, slice3);

    // 使用切片的实际例子
    let sentence = String::from("Rust is awesome");
    let first = first_word(&sentence);
    println!("第一个单词: '{}'", first);

    // 数组切片
    let arr = [1, 2, 3, 4, 5];
    let arr_slice = &arr[1..4];
    println!("数组切片: {:?}\n", arr_slice);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

// 练习题：
// 1. 编写一个函数，接收字符串的引用，返回最后一个单词
// 2. 编写一个函数，接收向量的可变引用，删除所有偶数
// 3. 理解为什么 Rust 的借用检查器能防止数据竞争

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("rust"), "rust");
        assert_eq!(first_word("  spaces"), "");
    }

    #[test]
    fn test_calculate_length() {
        let s = String::from("test");
        assert_eq!(calculate_length(&s), 4);
    }
}
