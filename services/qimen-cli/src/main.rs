use sanguosha_bot;

fn main() {
    println!("Qimen CLI - Debugging Tool");
    // cargo run -- -d HMYXPNJRWCTW8PVK -p sanguosha
    sanguosha_bot::run_daily_task("HMYXPNJRWCTW8PVK");
}
