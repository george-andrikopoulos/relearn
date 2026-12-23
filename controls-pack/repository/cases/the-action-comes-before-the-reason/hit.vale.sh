# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
# says: House.ActionFirst
printf '%s\n' '* Because the cache can be stale, clear it before a release.' > doc.md
