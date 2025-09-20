// threads2.rs
//
// Building on the last exercise, we want all of the threads to complete their
// work but this time the spawned threads need to be in charge of updating a
// shared value: JobStatus.jobs_completed
//
// Execute `rustlings hint threads2` or use the `hint` watch subcommand for a
// hint.
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// 定义包含共享计数器的结构体，用Mutex包装确保线程安全
struct JobStatus {
    jobs_completed: Mutex<u32>,
}

fn main() {
    // 使用Arc实现多线程共享所有权，内部包裹JobStatus实例
    let status = Arc::new(JobStatus {
        jobs_completed: Mutex::new(0), // 初始化计数器为0
    });

    let mut handles = vec![];

    for _ in 0..10 {
        // 克隆Arc指针，使每个线程都能共享同一个JobStatus实例
        let status_shared = Arc::clone(&status);

        // 创建线程
        let handle = thread::spawn(move || {
            // 线程休眠250毫秒模拟任务执行
            thread::sleep(Duration::from_millis(250));

            // 加锁并修改共享计数器（Mutex确保同一时间只有一个线程能修改）
            let mut jobs_completed = status_shared.jobs_completed.lock().unwrap();
            *jobs_completed += 1;
        });

        handles.push(handle);
    }

    // 等待所有线程执行完毕
    for handle in handles {
        handle.join().unwrap();
    }

    // 打印最终的任务完成数（需要先获取锁）
    println!("Jobs completed: {}", status.jobs_completed.lock().unwrap());
}
