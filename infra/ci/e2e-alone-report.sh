#!/usr/bin/env bash
# Says on an issue that the weekly run of « End-to-end, each file alone »
# failed (ADR-253): the files that failed alone, read from the lists the
# groups kept, the groups that kept none (they ran nothing), and the run.
# The issue still open under the same title gets a comment; otherwise one
# is opened. Nobody watches a scheduled run: an issue is what the next
# contribution reads.
#
# Usage: infra/ci/e2e-alone-report.sh LISTS GROUPS
#   LISTS   the directory holding each group's failed.txt, at any depth
#   GROUPS  how many groups ran
# Reads GITHUB_REPOSITORY, GITHUB_SERVER_URL and GITHUB_RUN_ID, and calls
# GitHub with `gh`, authenticated by GH_TOKEN.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: $0 LISTS GROUPS" >&2
  exit 2
fi
lists=$1
groups=$2
case "$groups" in '' | *[!0-9]*) echo "GROUPS is a number" >&2 && exit 2 ;; esac
title='Bout en bout : des fichiers échouent joués seuls'
run="$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID"

files=""
kept=0
if [ -d "$lists" ]; then
  kept=$(find "$lists" -type f -name failed.txt | wc -l)
  files=$(find "$lists" -type f -name failed.txt -exec cat {} + | LC_ALL=C sort -u)
fi
silent=$((groups - kept))

body=$(mktemp)
{
  echo "Le passage hebdomadaire qui joue chaque fichier de bout en bout seul, contre"
  echo "son propre démarrage de l’API (ADR-199, ADR-253), a échoué : $run"
  echo
  if [ -n "$files" ]; then
    echo "Fichiers en échec joués seuls :"
    echo
    while read -r file; do echo "- \`apps/web/$file\`"; done <<<"$files"
    echo
    echo "Un fichier qui ne passe qu’après d’autres compte sur ce qu’ils laissent : il"
    echo "règle d’abord ce qu’il lit en entier (CLAUDE.md, « Tests »). Les traces de"
    echo "chaque échec sont dans les artefacts de l’exécution."
  fi
  if [ "$silent" -ge "$groups" ]; then
    echo "Aucun fichier joué : la construction, la préparation ou la liste des tests a"
    echo "échoué avant eux."
  elif [ "$silent" -gt 0 ]; then
    [ -z "$files" ] || echo
    echo "$silent groupe(s) sur $groups n’ont joué aucun fichier (préparation ou liste des"
    echo "tests en échec) : leurs fichiers ne sont pas vérifiés par ce passage."
  fi
} >"$body"

number=$(gh api --paginate "repos/$GITHUB_REPOSITORY/issues?state=open&per_page=100" |
  jq -rs --arg title "$title" \
    '[.[][] | select(.title == $title and (has("pull_request") | not))][0].number // empty')

if [ -n "$number" ]; then
  gh api "repos/$GITHUB_REPOSITORY/issues/$number/comments" -F "body=@$body" --jq .html_url
else
  gh api "repos/$GITHUB_REPOSITORY/issues" -f "title=$title" -F "body=@$body" --jq .html_url
fi
