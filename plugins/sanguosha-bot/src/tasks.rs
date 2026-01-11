use qimen_core::vision::VisionEngine;
use qimen_core::input::InputController;
use anyhow::Result;

pub struct SanguoshaTasks {
    pub controller: InputController,
}

impl SanguoshaTasks {
    pub fn new(device_id: &str) -> Self {
        Self {
            controller: InputController::new(device_id),
        }
    }

    /// 执行每日签到
    pub fn do_checkin(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/btn_checkin.png", 0.6)? {
            println!("找到签到按钮: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    /// 执行元宝树摘取
    pub fn do_harvest_tree(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/tree_bubble.png", 0.6)? {
            println!("找到元宝气泡: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    /// 执行活动奖励领取
    pub fn do_collect_rewards(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/btn_collect.png", 0.6)? {
            println!("找到领取按钮: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    pub fn do_close_popup(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/btn_close.png", 0.6)? {
            println!("找到关闭/返回按钮: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    /// 进入特惠活动界面
    pub fn do_enter_special_offers(&self, scene_path: &str) -> Result<bool> {
        // 尝试寻找“每日特惠”页签，如果找到了说明已经在里面了
        if VisionEngine::find_template(scene_path, "assets/sanguosha/tab_daily_special.png", 0.6)?.is_some() {
            return Ok(true);
        }
        // 否则寻找大厅的“活动”入口 (这里暂时假设用户在大厅状态会自动触发进入，或者我们添加一个活动按钮模板)
        // 暂时先返回 false，等大厅特征补全
        Ok(false)
    }

    /// 在特惠界面执行领取
    pub fn do_collect_special_offer(&self, scene_path: &str) -> Result<bool> {
        // 首先确保在“每日特惠”页签
        if let Some(_) = VisionEngine::find_template(scene_path, "assets/sanguosha/tab_daily_special.png", 0.6)? {
            println!("当前在每日特惠页面");
            // 查找绿色的领取按钮
            if let Some(btn_pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/btn_collect_green.png", 0.6)? {
                println!("找到绿色领取按钮: {:?}", btn_pos);
                self.controller.tap(btn_pos.x, btn_pos.y);
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 进入特惠活动入口 (在大厅图标列表里)
    pub fn do_enter_tehui(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/icon_tehui.png", 0.6)? {
            println!("找到特惠活动入口: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    /// 进入元宝树入口 (在奖励菜单中)
    pub fn do_enter_tree(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/icon_yuanbaotree.png", 0.6)? {
            println!("找到元宝树入口: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    /// 进入签到界面入口 (在奖励菜单中)
    pub fn do_enter_checkin(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/icon_checkin_lobby.png", 0.6)? {
            println!("找到签到奖励入口: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    /// 处理补签弹窗 (点击取消)
    pub fn do_handle_supplementary_popup(&self, scene_path: &str) -> Result<bool> {
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/btn_cancel.png", 0.6)? {
            println!("检测到补签/购买弹窗，点击取消: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }

    pub fn do_start_game(&self, scene_path: &str) -> Result<bool> {
        // 查找“开始游戏”按钮
        if let Some(pos) = VisionEngine::find_template(scene_path, "assets/sanguosha/btn_start_game.png", 0.7)? {
            println!("找到“开始游戏”按钮: {:?}", pos);
            self.controller.tap(pos.x, pos.y);
            return Ok(true);
        }
        Ok(false)
    }
}
