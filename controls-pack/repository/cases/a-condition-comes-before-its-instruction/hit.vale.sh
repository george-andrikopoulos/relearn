# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
# says: House.ConditionFirst
printf '%s\n' 'Delete the lock file if the server has stopped.' > doc.md
