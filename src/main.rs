use std::{future::Future, thread, time::Duration};

use tokio::task;

struct F1Racer {
    name: String,
    completed_laps: u8,
    laps: u8,
    best_lap_time: f32,
    lap_times: Vec<f32>,
}

impl F1Racer {
    fn new() -> Self {
        F1Racer {
            name: "Max".to_string(),
            completed_laps: 0,
            laps: 5,
            best_lap_time: f32::MAX,
            lap_times: Vec::<f32>::from([79.2, 64.7, 72.5, 78.9, 88.0]),
        }
    }

    fn do_lap(&mut self) {
        println!("{} is on a new lap...", self.name);

        let lap_time = self.lap_times.pop();
        if lap_time.is_some() && lap_time.unwrap() < self.best_lap_time {
            self.best_lap_time = lap_time.unwrap()
        }
        self.completed_laps += 1
    }
}

impl Future for F1Racer {
    type Output = f32;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        println!("Thread assigned is ID: {:?}", thread::current().id());
        if self.completed_laps < self.laps {
            self.get_mut().do_lap();
            cx.waker().wake_by_ref();
            return std::task::Poll::Pending;
        }
        println!("{} has completed all laps...", self.name);
        println!("Best lap for {} is {}", self.name, self.best_lap_time);
        std::task::Poll::Ready(self.best_lap_time)
    }
}

#[tokio::main(flavor = "multi_thread", worker_threads = 8)]
async fn main() {
    let racer_max = F1Racer::new();
    let mut racer_lance = F1Racer::new();

    racer_lance.name = "Lance".to_string();
    racer_lance.lap_times.pop();
    racer_lance.lap_times.push(57.4);

    let handler_max = task::spawn(racer_max);
    let handler_lance = task::spawn(racer_lance);

    loop {
        if handler_lance.is_finished() && handler_max.is_finished() {
            println!("All racers have finished...");
            break;
        }
        thread::sleep(Duration::from_millis(300));
    }
}
