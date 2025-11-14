// Rust 生命周期学习模块

fn main() {
    println!("=== Rust 生命周期学习 ===\n");

    lifetime_basics();
    lifetime_in_structs();
}

/// 生命周期基础
fn lifetime_basics() {
    println!("1. 生命周期基础");
    println!("-----------------");

    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("最长的字符串是: {}", result);
    }
    println!();
}

// 生命周期注解
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

/// 结构体中的生命周期
fn lifetime_in_structs() {
    println!("2. 结构体中的生命周期");
    println!("-----------------");

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let excerpt = ImportantExcerpt { part: first_sentence };

    println!("摘录: {}\n", excerpt.part);
}

struct ImportantExcerpt<'a> {
    part: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("hello", "hi"), "hello");
        assert_eq!(longest("a", "abc"), "abc");
    }
}
