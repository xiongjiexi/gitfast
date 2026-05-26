use anyhow::Result;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::Mutex;

pub async fn execute_git_command(
    repo_path: &str,
    args: &[&str],
    log_sender: Option<tokio::sync::mpsc::Sender<String>>,
) -> Result<(Vec<String>, Vec<String>, i32)> {
    let command_str = format!("git {}", args.join(" "));
    
    if let Some(sender) = log_sender.clone() {
        let _ = sender.send(format!("> {}", command_str)).await;
    }

    let mut child = Command::new("git")
        .args(args)
        .current_dir(repo_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();

    let mut stdout_reader = BufReader::new(stdout).lines();
    let mut stderr_reader = BufReader::new(stderr).lines();

    let stdout_lines = Arc::new(Mutex::new(Vec::new()));
    let stderr_lines = Arc::new(Mutex::new(Vec::new()));

    let sender_clone = log_sender.clone();
    let stdout_lines_clone = stdout_lines.clone();
    let stdout_task = async move {
        while let Some(line) = stdout_reader.next_line().await? {
            if let Some(sender) = &sender_clone {
                let _ = sender.send(line.clone()).await;
            }
            stdout_lines_clone.lock().await.push(line);
        }
        Ok::<_, anyhow::Error>(())
    };

    let sender_clone = log_sender.clone();
    let stderr_lines_clone = stderr_lines.clone();
    let stderr_task = async move {
        while let Some(line) = stderr_reader.next_line().await? {
            if let Some(sender) = &sender_clone {
                let _ = sender.send(line.clone()).await;
            }
            stderr_lines_clone.lock().await.push(line);
        }
        Ok::<_, anyhow::Error>(())
    };

    let (_, _) = tokio::join!(stdout_task, stderr_task);

    let exit_status = child.wait().await?;
    let exit_code = exit_status.code().unwrap_or(-1);

    let stdout_result = Arc::try_unwrap(stdout_lines).unwrap().into_inner();
    let stderr_result = Arc::try_unwrap(stderr_lines).unwrap().into_inner();

    Ok((stdout_result, stderr_result, exit_code))
}
