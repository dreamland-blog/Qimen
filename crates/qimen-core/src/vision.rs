use opencv::prelude::*;
use opencv::{imgcodecs, imgproc, core};
use anyhow::Result;

pub struct VisionEngine;

impl VisionEngine {
    /// 在大图(scene)中查找小图(template)，返回中心坐标
    pub fn find_template(scene_path: &str, template_path: &str, threshold: f32) -> Result<Option<core::Point>> {
        // 1. 读取图片
        let scene = imgcodecs::imread(scene_path, imgcodecs::IMREAD_COLOR)?;
        let template = imgcodecs::imread(template_path, imgcodecs::IMREAD_COLOR)?;
        
        if scene.empty() || template.empty() {
            return Ok(None);
        }

        // 2. 匹配逻辑
        let mut result = core::Mat::default();
        imgproc::match_template(&scene, &template, &mut result, imgproc::TM_CCOEFF_NORMED, &core::no_array())?;

        let mut min_val = 0.0;
        let mut max_val = 0.0;
        let mut min_loc = core::Point::default();
        let mut max_loc = core::Point::default();
        
        core::min_max_loc(&result, Some(&mut min_val), Some(&mut max_val), Some(&mut min_loc), Some(&mut max_loc), &core::no_array())?;

        // 3. 返回结果
        if max_val >= threshold as f64 {
            // 计算中心点
            let center_x = max_loc.x + template.cols() / 2;
            let center_y = max_loc.y + template.rows() / 2;
            Ok(Some(core::Point::new(center_x, center_y)))
        } else {
            Ok(None)
        }
    }
}
