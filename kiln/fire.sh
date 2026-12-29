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
    gh issue comment "$NUMBER" --body "今天的窯位滿了：同一個帳號一天最多燒三只，明天再來。"
    gh issue close "$NUMBER" --reason "not planned"
    exit 0
    ;;
  *)
    gh issue comment "$NUMBER" --body "這個標題窯認不得。請回到[主頁]($page)，從六只盞裡選一只。"
    gh issue close "$NUMBER" --reason "not planned"
    exit 0
    ;;
esac

stem=$(printf 'shelf/%04d' "$((10#$NUMBER))")
name=$(jq -r .name "$stem.json")
note=$(jq -r .note "$stem.json")
seed=$(jq -r .seed "$stem.json")
kind=$(jq -r .kind "$stem.json")
kiln/publish.sh "留一只盞：第 $NUMBER 號，$name" "$stem-day.webp" "$stem-night.webp" "$stem.json"

raw="https://raw.githubusercontent.com/$GH_REPO/main/$stem"
lead="出窯了：**$name**。"
if [[ $kind == yohen ]]; then
  lead="出窯了。你選的不是它，火卻燒成了**曜變**。"
fi
gh issue comment "$NUMBER" --body-file - << REPLY
$lead

<picture><source media="(prefers-color-scheme: dark)" srcset="$raw-night.webp"><img src="$raw-day.webp" width="420" alt="$name釉的盞"></picture>

$note

它已經擺上[架子]($page)。種子是 \`$seed\`，不會有第二只。謝謝你來。
REPLY
gh issue close "$NUMBER" --reason completed
