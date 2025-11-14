// Rust 并发编程学习模块

use std::thread;
use std::time::Duration;
use std::sync::{mpsc, Arc, Mutex};

fn main() {
    println!("=== Rust 并发编程学习 ===\n");

    threads_demo();
    message_passing();
    shared_state();
}

/// 线程演示
fn threads_demo() {
    println!("1. 线程");
    println!("-----------------");

    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("子线程: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..3 {
        println!("主线程: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap();
    println!();
}

/// 消息传递
fn message_passing() {
    println!("2. 消息传递（通道）");
    println!("-----------------");

    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("thread"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });

    for received in rx {
        println!("收到: {}", received);
    }
    println!();
}

/// 共享状态
fn shared_state() {
    println!("3. 共享状态（Mutex）");
    println!("-----------------");

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("计数器结果: {}\n", *counter.lock().unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thread_spawn() {
        let handle = thread::spawn(|| {
            42
        });
        assert_eq!(handle.join().unwrap(), 42);
    }
}
