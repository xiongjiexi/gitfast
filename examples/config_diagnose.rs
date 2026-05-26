use std::fs;

fn main() {
    println!("==================================");
    println!("gitfast 配置诊断程序");
    println!("==================================\n");

    // 获取配置路径
    let config_paths = vec![
        dirs::config_dir()
            .map(|p| p.join("gitfast").join("config.toml")),
    ];

    println!("1. 检查配置文件...\n");

    for config_path_opt in config_paths {
        if let Some(config_path) = config_path_opt {
            println!("检查: {:?}", config_path);

            if config_path.exists() {
                println!("✓ 配置文件存在\n");

                println!("配置文件内容:");
                println!("---");
                if let Ok(content) = fs::read_to_string(&config_path) {
                    println!("{}", content);
                }
                println!("---\n");

                // 解析配置
                if let Ok(content) = fs::read_to_string(&config_path) {
                    if let Some(config) = parse_config(&content) {
                        println!("2. 解析的仓库列表:");
                        println!("   {:?}", config.repositories);
                        println!("   last_repository: {:?}\n", config.last_repository);

                        println!("3. 验证仓库有效性:\n");

                        for repo_path in &config.repositories {
                            println!("检查: {}", repo_path);
                            let path = std::path::Path::new(repo_path);

                            if !path.exists() {
                                println!("   ✗ 路径不存在");
                            } else if !path.join(".git").exists() {
                                println!("   ✗ 不是有效的 Git 仓库（缺少 .git 目录）");
                            } else {
                                println!("   ✓ 有效的 Git 仓库");

                                // 尝试打开仓库
                                match git2::Repository::open(repo_path) {
                                    Ok(repo) => {
                                        match repo.head() {
                                            Ok(head) => {
                                                let branch = head.shorthand().unwrap_or("HEAD detached");
                                                println!("   ✓ Git 仓库可读，当前分支: {}", branch);
                                            }
                                            Err(e) => {
                                                println!("   ✗ 无法读取 HEAD: {}", e);
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        println!("   ✗ 无法打开 Git 仓库: {}", e);
                                    }
                                }
                            }
                            println!();
                        }

                        println!("4. 检查重复路径:");
                        let mut seen = std::collections::HashSet::new();
                        let mut duplicates = Vec::new();

                        for repo in &config.repositories {
                            if !seen.insert(repo) {
                                duplicates.push(repo.clone());
                            }
                        }

                        if duplicates.is_empty() {
                            println!("   ✓ 没有重复路径\n");
                        } else {
                            println!("   ⚠ 发现重复路径:");
                            for dup in &duplicates {
                                println!("     - {}", dup);
                            }
                            println!();
                        }
                    }
                }
            } else {
                println!("✗ 配置文件不存在\n");
            }
        }
    }

    println!("5. 建议:");
    println!("   - 确保所有仓库路径都是绝对路径");
    println!("   - 确保路径指向有效的 Git 仓库");
    println!("   - 如果修改了配置文件，请重启 gitfast");
    println!();
}

struct Config {
    repositories: Vec<String>,
    last_repository: Option<String>,
}

fn parse_config(content: &str) -> Option<Config> {
    let mut repositories = Vec::new();
    let mut last_repository = None;

    // 简单的 TOML 解析
    for line in content.lines() {
        let line = line.trim();

        // 解析 repositories 数组
        if line.starts_with("repositories") && line.contains('[') {
            // 提取数组内容
            if let Some(start) = line.find('[') {
                if let Some(end) = line.rfind(']') {
                    let array_content = &line[start+1..end];
                    // 提取每个路径
                    for item in array_content.split(',') {
                        let item = item.trim().trim_matches('"').trim_matches(',');
                        if !item.is_empty() && !item.starts_with('[') {
                            repositories.push(item.to_string());
                        }
                    }
                }
            }
        }

        // 解析 last_repository
        if line.starts_with("last_repository") && line.contains('=') {
            if let Some(quote_start) = line.find('"') {
                if let Some(quote_end) = line[quote_start+1..].find('"') {
                    let value = &line[quote_start+1..quote_start+1+quote_end];
                    last_repository = Some(value.to_string());
                }
            }
        }
    }

    if repositories.is_empty() {
        None
    } else {
        Some(Config { repositories, last_repository })
    }
}
