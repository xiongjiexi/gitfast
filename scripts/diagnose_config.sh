#!/bin/bash

echo "=================================="
echo "gitfast 配置问题诊断工具"
echo "=================================="
echo ""

# 配置文件位置
CONFIG_PATH="$HOME/Library/Application Support/gitfast/config.toml"

echo "1. 检查配置文件是否存在..."
if [ -f "$CONFIG_PATH" ]; then
    echo "✓ 配置文件存在: $CONFIG_PATH"
    echo ""
    echo "配置文件内容："
    echo "---"
    cat "$CONFIG_PATH"
    echo "---"
    echo ""
else
    echo "✗ 配置文件不存在: $CONFIG_PATH"
    exit 1
fi

echo ""
echo "2. 验证配置文件格式..."
if grep -q '^\[' "$CONFIG_PATH" 2>/dev/null; then
    echo "✗ 配置文件格式错误：应该使用 repositories = [...] 格式"
    echo "当前格式看起来像是数组定义格式"
    exit 1
else
    echo "✓ TOML 格式看起来正确"
fi

echo ""
echo "3. 提取并验证仓库路径..."

# 提取 repositories 数组中的路径
REPOS=$(grep 'repositories' "$CONFIG_PATH" | sed -E 's/.*=\s*\[([^]]+)\].*/\1/' | tr ',' '\n' | sed 's/"//g' | sed 's/^ *//' | sed 's/ *$//')

echo "找到的仓库路径："
echo "$REPOS"
echo ""

while IFS= read -r repo_path; do
    if [ -z "$repo_path" ]; then
        continue
    fi
    
    echo "检查: $repo_path"
    
    if [ ! -d "$repo_path" ]; then
        echo "  ✗ 目录不存在"
    elif [ ! -d "$repo_path/.git" ]; then
        echo "  ✗ 不是有效的 Git 仓库（缺少 .git 目录）"
    else
        echo "  ✓ 有效的 Git 仓库"
        # 尝试用 git2 打开
        if command -v git &> /dev/null; then
            cd "$repo_path" 2>/dev/null && git rev-parse --git-dir &>/dev/null
            if [ $? -eq 0 ]; then
                echo "  ✓ Git CLI 验证通过"
            else
                echo "  ✗ Git CLI 验证失败"
            fi
        fi
    fi
    echo ""
done <<< "$REPOS"

echo ""
echo "4. 检查重复路径..."
echo "$REPOS" | sort | uniq -d | while read -r dup; do
    echo "  ⚠ 发现重复路径: $dup"
done

echo ""
echo "5. 建议..."
echo "  - 确保所有仓库路径都是绝对路径"
echo "  - 确保路径指向有效的 Git 仓库"
echo "  - 如果修改了配置文件，请重启 gitfast"
echo ""
echo "诊断完成"
