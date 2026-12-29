#!/usr/bin/env bash
# 把這次燒出來的檔案放上 main。
# 用法：kiln/publish.sh <提交訊息> <路徑>…
#
# 兩座窯可能同時開：推送被拒時，回到最新的 main，只放回自己這次的檔案，再重寫 README。
set -euo pipefail
message=$1
shift
keep=$(mktemp -d)
tar -cf "$keep/mine.tar" "$@"
for try in 1 2 3 4 5 6 7 8; do
  git fetch -q origin main
  git reset -q --hard origin/main
  tar -xf "$keep/mine.tar"
  kiln/target/release/kiln readme
  git add -- README.md "$@"
  if git diff --cached --quiet; then
    echo "沒有變動"
    exit 0
  fi
  git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' commit -q -m "$message"
  if git push -q origin HEAD:main; then
    exit 0
  fi
  sleep $((try * 3))
done
echo "推送失敗" >&2
exit 1
