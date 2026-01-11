pub mod state_machine;
pub mod tasks;

use crate::state_machine::SanguoshaStateMachine;
use qimen_core::device::DeviceManager;

pub fn run_daily_task(device_id: &str) {
    let mut sm = SanguoshaStateMachine::new(device_id);
    
    loop {
        // 1. 截图
        let screenshot = format!("/tmp/screen_{}.png", device_id);
        if let Err(e) = DeviceManager::take_screenshot(device_id, &screenshot) {
            eprintln!("截图失败: {:?}", e);
            std::thread::sleep(std::time::Duration::from_secs(2));
            continue;
        }
        
        // 2. 状态驱动
        if let Err(e) = sm.step(&screenshot) {
            eprintln!("状态运行出错: {:?}", e);
            break;
        }

        // 保存当前阶段截图供用户查看
        let stage_save = format!("assets/sanguosha/stage_{:?}.png", sm.state);
        let _ = std::fs::copy(&screenshot, &stage_save);

        if sm.state == crate::state_machine::BotState::Finished {
            break;
        }
        
        // 降低循环频率
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
