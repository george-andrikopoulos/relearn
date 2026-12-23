# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
# says: House.SayWhatToDo
printf '%s\n' 'Do not restart the server unless the queue is not empty.' > doc.md
