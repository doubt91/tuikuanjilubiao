use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use log::debug;
use reqwest::Client;
use tokio::spawn;
use tokio::sync::Mutex;
use tokio::time::sleep;

mod terminal;

pub fn start_se_heartbeat(client: Client, se: Arc<Mutex<HashMap<i64, String>>>) {
    spawn(async move {
        loop {
            for (id, addr) in se.lock().await.iter() {
                sleep(Duration::from_secs(5)).await;
                // 发送 GET 请求
                match client.get(format!("{}/heartbeat", addr)).send().await {
                    Ok(response) => {
                        // 打印响应状态和版本
                        debug!(
                            "心跳成功！状态: {} 协议: {:?}",
                            response.status(),
                            response.version()
                        );

                        // 如需读取响应体（注意：会消耗响应流）
                        // let body = response.text().await.unwrap();
                        // println!("响应内容: {}", body);
                    }
                    Err(e) => {
                        // 处理错误（网络问题、DNS解析失败等）
                        eprintln!("心跳请求失败: {}", e);
                    }
                }
            }
        }
    });
}
