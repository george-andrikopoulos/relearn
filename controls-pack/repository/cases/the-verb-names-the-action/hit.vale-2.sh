# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
# says: House.NamesWhoActs
printf '%s\n' 'A decision about the retry budget must be made before deployment.' > doc.md
