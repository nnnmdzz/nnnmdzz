#!/usr/bin/env bash
# 讀取公開的貢獻圖，寫成 data/contributions.json。
# 用法：kiln/contributions.sh <帳號>（需要 GH_TOKEN，只讀公開資料）
set -euo pipefail
login=$1
mkdir -p data
# shellcheck disable=SC2016 # $l 是 GraphQL 的變數，不是殼層的
gh api graphql -F l="$login" -f query='
  query($l: String!) {
    user(login: $l) {
      contributionsCollection {
        contributionCalendar {
          totalContributions
          weeks { firstDay contributionDays { contributionCount } }
        }
      }
    }
  }' --jq '
  .data.user.contributionsCollection.contributionCalendar
  | { total: .totalContributions, weeks: [.weeks[] | { start: .firstDay, days: [.contributionDays[].contributionCount] }] }
  ' > data/contributions.json.new
# 讀到空的就停下來，不要把好的資料蓋掉。
jq -e '(.weeks | length) >= 50 and all(.weeks[].days; length >= 1 and length <= 7)' data/contributions.json.new > /dev/null
jq -c . data/contributions.json.new > data/contributions.json
rm data/contributions.json.new
