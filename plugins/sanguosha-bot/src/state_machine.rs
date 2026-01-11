use crate::tasks::SanguoshaTasks;
use qimen_core::vision::VisionEngine;
use qimen_core::device::DeviceManager;
use anyhow::Result;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum BotState {
    Idle,           // 初始状态
    Starting,        // 启动中
    InLobby,        // 在游戏大厅
    InCheckin,      // 在签到界面
    InTree,         // 在元宝树界面
    InSpecialOffers, // 在特惠活动界面
    Finished,       // 任务完成
}

pub struct SanguoshaStateMachine {
    pub device_id: String,
    pub state: BotState,
    pub tasks: SanguoshaTasks,
}

impl SanguoshaStateMachine {
    pub fn new(device_id: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
            state: BotState::Idle,
            tasks: SanguoshaTasks::new(device_id),
        }
    }

    pub fn step(&mut self, screenshot: &str) -> Result<()> {
        println!("当前状态: {:?}", self.state);
        
        // 1. 激进的界面捷径检测 (Shortcut Detection)
        if self.state != BotState::Finished {
            // 如果看到了签到按钮 (说明在大厅或签到弹窗中)
            if self.tasks.do_checkin(screenshot)? {
                if self.state != BotState::InCheckin {
                    println!(">>>> [捷径检测] 发现签到按钮，进入签到处理 <<<<");
                    self.state = BotState::InCheckin;
                    return Ok(());
                }
            }
            
            // 如果看到了“每日特惠”页签，说明在特惠活动中
            if self.state != BotState::InSpecialOffers {
                if VisionEngine::find_template(screenshot, "assets/sanguosha/tab_daily_special.png", 0.6)?.is_some() {
                    println!(">>>> [捷径检测] 发现特惠界面，进入特惠处理 <<<<");
                    self.state = BotState::InSpecialOffers;
                    return Ok(());
                }
            }
        }

        match self.state {
            BotState::Idle => {
                println!("执行尝试启动游戏 (Package: com.bf.sgs.hdexp)...");
                let _ = DeviceManager::launch_app(&self.device_id, "com.bf.sgs.hdexp");
                self.state = BotState::Starting;
            }
            BotState::Starting => {
                println!("等待游戏进入主界面，并尝试点击“开始游戏”或关闭干扰弹窗...");
                if self.tasks.do_start_game(screenshot)? {
                    println!("成功点击启动按钮");
                } else if self.tasks.do_close_popup(screenshot)? {
                    println!("关闭了启动过程中的干扰按钮/弹窗");
                }
            }
            BotState::InLobby => {
                // 优先级任务
                if self.tasks.do_enter_checkin(screenshot)? {
                    self.state = BotState::InCheckin;
                } else if self.tasks.do_enter_tehui(screenshot)? {
                    self.state = BotState::InSpecialOffers;
                } else if self.tasks.do_enter_tree(screenshot)? {
                    self.state = BotState::InTree;
                } else if self.tasks.do_harvest_tree(screenshot)? {
                    // 兜底：如果直接在大厅看到了气泡
                    self.state = BotState::InTree;
                } else {
                    println!("大厅内未发现可执行任务，可能已经全部完成");
                    self.state = BotState::Finished;
                }
            }
            BotState::InCheckin => {
                // 首先处理可能的补签弹窗 (防止浪费元宝)
                if self.tasks.do_handle_supplementary_popup(screenshot)? {
                    println!("处理了补签弹窗，继续检查签到...");
                    return Ok(());
                }

                // 执行正常签到
                if self.tasks.do_checkin(screenshot)? {
                    println!("正在点击签到...");
                } else {
                    println!("签到完成或未找到按钮，尝试关闭弹窗并返回大厅");
                    if self.tasks.do_close_popup(screenshot)? {
                        self.state = BotState::InLobby;
                    } else {
                        self.state = BotState::InLobby;
                    }
                }
            }
            BotState::InSpecialOffers => {
                if self.tasks.do_collect_special_offer(screenshot)? {
                    println!("正在领取特惠奖励...");
                } else {
                    println!("特惠奖励领取完毕，尝试返回...");
                    if self.tasks.do_close_popup(screenshot)? {
                        self.state = BotState::InLobby;
                    } else {
                        self.state = BotState::InLobby;
                    }
                }
            }
            BotState::InTree => {
                if self.tasks.do_harvest_tree(screenshot)? {
                    println!("收获元宝中...");
                } else {
                    println!("元宝树处理完毕，尝试返回大厅...");
                    if self.tasks.do_close_popup(screenshot)? {
                        self.state = BotState::InLobby;
                    } else {
                        self.state = BotState::InLobby;
                    }
                }
            }
            BotState::Finished => {
                println!("所有任务执行完毕！");
            }
        }
        Ok(())
    }
}
