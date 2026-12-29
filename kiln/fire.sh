#!/usr/bin/env bash
# 依一則 issue 燒一只盞：讀標題與開單的人、燒、放上架子、回覆、關閉。
# 環境變數：NUMBER、GH_REPO、GH_TOKEN
#
# 標題與帳號來自陌生人：一律當資料傳，比對與檢查在 kiln/src/shelf.rs。
set -euo pipefail
[[ $NUMBER =~ ^[0-9]+$ ]]
issue=$(gh api "repos/$GH_REPO/issues/$NUMBER")
title=$(jq -r .title <<< "$issue")
login=$(jq -r .user.login <<< "$issue")
result=$(kiln/target/release/kiln fire "$title" "$login" "$NUMBER" "$(date -u +%F)")
page="https://github.com/${GH_REPO%%/*}"

case $result in
  fired) ;;
  full)
    gh issue comment "$NUMBER" --body "同一个账号每天最多留三只，请明天再来。"
    gh issue close "$NUMBER" --reason "not planned"
    exit 0
    ;;
  *)
    gh issue comment "$NUMBER" --body "未识别该标题。请从[主页]($page)的六只盏里选一只。"
    gh issue close "$NUMBER" --reason "not planned"
    exit 0
    ;;
esac

stem=$(printf 'shelf/%04d' "$((10#$NUMBER))")
name=$(jq -r .name "$stem.json")
kind=$(jq -r .kind "$stem.json")
kiln/publish.sh "留一只盏：$login，$name" "$stem-day.webp" "$stem-night.webp" "$stem.json"

raw="https://raw.githubusercontent.com/$GH_REPO/main/$stem"
lead="**$name**，已摆上[主页]($page)。谢谢。"
if [[ $kind == yohen ]]; then
  lead="你选的不是它，火却烧成了**$name**。已摆上[主页]($page)，谢谢。"
fi
gh issue comment "$NUMBER" --body-file - << REPLY
<picture><source media="(prefers-color-scheme: dark)" srcset="$raw-night.webp"><img src="$raw-day.webp" width="420" alt="$name盏"></picture>

$lead
REPLY
gh issue close "$NUMBER" --reason completed
