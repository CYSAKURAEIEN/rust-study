// Rust 泛型和 Trait 学习模块

fn main() {
    println!("=== Rust 泛型和 Trait 学习 ===\n");

    generic_functions();
    generic_structs();
    traits_demo();
    trait_bounds();
}

/// 泛型函数
fn generic_functions() {
    println!("1. 泛型函数");
    println!("-----------------");

    let numbers = vec![34, 50, 25, 100, 65];
    let result = largest(&numbers);
    println!("最大值: {}", result);

    let chars = vec!['y', 'm', 'a', 'q'];
    let result = largest(&chars);
    println!("最大字符: {}\n", result);
}

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

/// 泛型结构体
fn generic_structs() {
    println!("2. 泛型结构体");
    println!("-----------------");

    let integer_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.0, y: 4.0 };

    println!("整数点: ({}, {})", integer_point.x, integer_point.y);
    println!("浮点点: ({}, {})\n", float_point.x, float_point.y);
}

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

/// Trait 演示
fn traits_demo() {
    println!("3. Trait（特征）");
    println!("-----------------");

    let article = NewsArticle {
        headline: String::from("Rust 1.70 发布"),
        content: String::from("Rust 新版本带来许多改进..."),
    };

    let tweet = Tweet {
        username: String::from("rust_lang"),
        content: String::from("Rust 很棒！#rustlang"),
    };

    println!("文章摘要: {}", article.summarize());
    println!("推文摘要: {}\n", tweet.summarize());
}

trait Summary {
    fn summarize(&self) -> String {
        String::from("(阅读更多...)")
    }
}

struct NewsArticle {
    headline: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}", self.headline)
    }
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

/// Trait Bound 演示
fn trait_bounds() {
    println!("4. Trait Bound");
    println!("-----------------");

    let pair = Pair::new(10, 20);
    pair.cmp_display();
    println!();
}

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: std::fmt::Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("最大值是 x = {}", self.x);
        } else {
            println!("最大值是 y = {}", self.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_largest() {
        let numbers = vec![34, 50, 25];
        assert_eq!(*largest(&numbers), 50);
    }
}
