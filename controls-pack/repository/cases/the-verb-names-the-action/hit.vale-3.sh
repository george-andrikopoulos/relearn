# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
# says: House.VerbNamesAction
printf '%s\n' 'Verification of the allowlist is performed by the end-to-end tests.' > doc.md
