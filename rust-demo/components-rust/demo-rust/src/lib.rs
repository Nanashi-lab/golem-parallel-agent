use futures::join;
use golem_rust::{agent_definition, agent_implementation};
use std::thread;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------
// DurableWorker — durable agent, sleeps 2s then returns a message
// ---------------------------------------------------------------------------

#[agent_definition]
pub trait DurableWorker {
    fn new(name: String) -> Self;
    fn work(&mut self, id: u32) -> String;
}

struct DurableWorkerImpl {
    name: String,
}

#[agent_implementation]
impl DurableWorker for DurableWorkerImpl {
    fn new(name: String) -> Self {
        Self { name }
    }

    fn work(&mut self, id: u32) -> String {
        println!("[DurableWorker:{}] work called — id={}, sleeping 2s...", self.name, id);
        thread::sleep(Duration::from_secs(2));
        println!("[DurableWorker:{}] work done — id={}", self.name, id);
        format!("DurableWorker {} task {} done", self.name, id)
    }
}

// ---------------------------------------------------------------------------
// EphemeralWorker — ephemeral agent, sleeps 2s then returns a message
// ---------------------------------------------------------------------------

#[agent_definition(mode = "ephemeral")]
pub trait EphemeralWorker {
    fn new() -> Self;
    fn work(&mut self, id: u32) -> String;
}

struct EphemeralWorkerImpl;

#[agent_implementation]
impl EphemeralWorker for EphemeralWorkerImpl {
    fn new() -> Self {
        Self
    }

    fn work(&mut self, id: u32) -> String {
        println!("[EphemeralWorker] work called — id={}, sleeping 2s...", id);
        thread::sleep(Duration::from_secs(2));
        println!("[EphemeralWorker] work done — id={}", id);
        format!("EphemeralWorker task {} done", id)
    }
}

// ---------------------------------------------------------------------------
// ParallelTestAgent — ephemeral, has three functions to test RPC patterns
// ---------------------------------------------------------------------------

#[agent_definition(mode = "ephemeral")]
pub trait ParallelTestAgent {
    fn new() -> Self;
    /// Test parallel RPC to 3 DURABLE workers — should succeed (~2s)
    async fn test_durable(&mut self) -> Vec<String>;
    /// Test single RPC to 1 EPHEMERAL worker — should succeed
    async fn test_ephemeral_single(&mut self) -> String;
    /// Test parallel RPC to 3 EPHEMERAL workers — expected to fail
    async fn test_ephemeral(&mut self) -> Vec<String>;
}

struct ParallelTestAgentImpl;

#[agent_implementation]
impl ParallelTestAgent for ParallelTestAgentImpl {
    fn new() -> Self {
        Self
    }

    async fn test_durable(&mut self) -> Vec<String> {
        println!("[ParallelTestAgent] test_durable — launching 3 DurableWorkers in parallel...");
        let start = Instant::now();

        // Create workers and dispatch calls — workers must outlive futures
        let mut w1 = DurableWorkerClient::get("worker-1".to_string());
        let mut w2 = DurableWorkerClient::get("worker-2".to_string());
        let mut w3 = DurableWorkerClient::get("worker-3".to_string());

        println!("[ParallelTestAgent] dispatching DurableWorker worker-1 with id=1");
        let f1 = w1.work(1);
        println!("[ParallelTestAgent] dispatching DurableWorker worker-2 with id=2");
        let f2 = w2.work(2);
        println!("[ParallelTestAgent] dispatching DurableWorker worker-3 with id=3");
        let f3 = w3.work(3);

        println!("[ParallelTestAgent] all 3 durable calls dispatched, awaiting concurrently with join!...");

        let (r1, r2, r3) = join!(f1, f2, f3);

        println!("[ParallelTestAgent] durable result 1: {}", r1);
        println!("[ParallelTestAgent] durable result 2: {}", r2);
        println!("[ParallelTestAgent] durable result 3: {}", r3);

        let results = vec![r1, r2, r3];
        let elapsed = start.elapsed();
        println!("[ParallelTestAgent] test_durable done in {}ms — results: {:?}", elapsed.as_millis(), results);
        results
    }

    async fn test_ephemeral_single(&mut self) -> String {
        println!("[ParallelTestAgent] test_ephemeral_single — calling 1 EphemeralWorker...");
        let start = Instant::now();
        let mut worker = EphemeralWorkerClient::get();
        println!("[ParallelTestAgent] dispatching EphemeralWorker with id=1");
        let result = worker.work(1).await;
        let elapsed = start.elapsed();
        println!("[ParallelTestAgent] test_ephemeral_single done in {}ms — result: {}", elapsed.as_millis(), result);
        result
    }

    async fn test_ephemeral(&mut self) -> Vec<String> {
        println!("[ParallelTestAgent] test_ephemeral — launching 3 EphemeralWorkers in parallel...");
        let start = Instant::now();

        // Create workers and dispatch calls — workers must outlive futures
        let mut w1 = EphemeralWorkerClient::get();
        let mut w2 = EphemeralWorkerClient::get();
        let mut w3 = EphemeralWorkerClient::get();

        println!("[ParallelTestAgent] dispatching EphemeralWorker with id=1");
        let f1 = w1.work(1);
        println!("[ParallelTestAgent] dispatching EphemeralWorker with id=2");
        let f2 = w2.work(2);
        println!("[ParallelTestAgent] dispatching EphemeralWorker with id=3");
        let f3 = w3.work(3);

        println!("[ParallelTestAgent] all 3 ephemeral calls dispatched, awaiting concurrently with join!...");

        let (r1, r2, r3) = join!(f1, f2, f3);

        println!("[ParallelTestAgent] ephemeral result 1: {}", r1);
        println!("[ParallelTestAgent] ephemeral result 2: {}", r2);
        println!("[ParallelTestAgent] ephemeral result 3: {}", r3);

        let results = vec![r1, r2, r3];
        let elapsed = start.elapsed();
        println!("[ParallelTestAgent] test_ephemeral done in {}ms — results: {:?}", elapsed.as_millis(), results);
        results
    }
}
