use rand::thread_rng;
use rand_distr::{Normal, Distribution};

pub struct InputController {
    #[allow(dead_code)]
    device_id: String,
}

impl InputController {
    pub fn new(device_id: &str) -> Self {
        Self {
            device_id: device_id.to_string(),
        }
    }

    pub fn tap(&self, x: i32, y: i32) {
        let mut rng = thread_rng();
        // 生成正态分布偏移量，标准差为 5 像素
        let normal = Normal::new(0.0, 5.0).unwrap();
        
        let rand_x = x + normal.sample(&mut rng) as i32;
        let rand_y = y + normal.sample(&mut rng) as i32;

        println!("ADB 点击: {}, {}", rand_x, rand_y);
        let _ = std::process::Command::new("adb")
            .args(&["-s", &self.device_id, "shell", "input", "tap", &rand_x.to_string(), &rand_y.to_string()])
            .status();
    }
}
