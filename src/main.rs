use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let task1 = tokio::spawn(async {
        sleep(Duration::from_secs(3)).await;
        println!("Task 1 completed after 3 seconds");
    });

    let task2 = tokio::spawn(async {
        sleep(Duration::from_secs(2)).await;
        println!("Task 2 completed after 2 seconds");
    });

    let task3 = tokio::spawn(async {
        sleep(Duration::from_secs(1)).await;
        println!("Task 3 completed after 1 second");
    });

    let _ = tokio::join!(task1, task2, task3);
}
