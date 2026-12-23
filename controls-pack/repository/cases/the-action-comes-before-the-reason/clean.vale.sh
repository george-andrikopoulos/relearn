# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
printf '%s\n' '* Clear the cache before a release, because it can be stale.' > doc.md
