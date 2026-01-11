use std::process::Command;
use anyhow::Result;

pub struct DeviceManager;

impl DeviceManager {
    pub fn take_screenshot(device_id: &str, output_path: &str) -> Result<()> {
        let output = Command::new("adb")
            .args(&["-s", device_id, "exec-out", "screencap", "-p"])
            .output()?;
        
        if !output.status.success() {
            return Err(anyhow::anyhow!("Failed to execute adb screencap: {:?}", String::from_utf8_lossy(&output.stderr)));
        }

        if output.stdout.is_empty() {
             return Err(anyhow::anyhow!("Captured screenshot is empty"));
        }

        std::fs::write(output_path, &output.stdout)?;
        Ok(())
    }

    pub fn launch_app(device_id: &str, package_name: &str) -> Result<()> {
        let status = Command::new("adb")
            .args(&["-s", device_id, "shell", "monkey", "-p", package_name, "1"])
            .status()?;
        
        if !status.success() {
            return Err(anyhow::anyhow!("Failed to launch app: {}", package_name));
        }

        Ok(())
    }
}
