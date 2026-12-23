# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
printf '%s\n' 'If the server has stopped, delete the lock file. Ask if you are not sure.' > doc.md
