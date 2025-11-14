// Rust 智能指针学习模块

use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    println!("=== Rust 智能指针学习 ===\n");

    box_demo();
    rc_demo();
    refcell_demo();
}

/// Box<T> 演示
fn box_demo() {
    println!("1. Box<T> - 堆分配");
    println!("-----------------");

    let b = Box::new(5);
    println!("Box 值: {}", b);

    // 递归类型
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))));
    println!("创建了递归链表\n");
}

enum List {
    Cons(i32, Box<List>),
    Nil,
}

/// Rc<T> 演示
fn rc_demo() {
    println!("2. Rc<T> - 引用计数");
    println!("-----------------");

    let a = Rc::new(5);
    println!("a 的引用计数: {}", Rc::strong_count(&a));

    let b = Rc::clone(&a);
    println!("创建 b 后，a 的引用计数: {}", Rc::strong_count(&a));

    {
        let c = Rc::clone(&a);
        println!("创建 c 后，a 的引用计数: {}", Rc::strong_count(&a));
    }

    println!("c 离开作用域后，a 的引用计数: {}\n", Rc::strong_count(&a));
}

/// RefCell<T> 演示
fn refcell_demo() {
    println!("3. RefCell<T> - 内部可变性");
    println!("-----------------");

    let value = RefCell::new(5);
    *value.borrow_mut() += 10;
    println!("RefCell 值: {}\n", value.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_box() {
        let b = Box::new(42);
        assert_eq!(*b, 42);
    }

    #[test]
    fn test_rc() {
        let a = Rc::new(5);
        let b = Rc::clone(&a);
        assert_eq!(Rc::strong_count(&a), 2);
    }
}
