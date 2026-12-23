# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion doc.md
# says: House.OneIdea
printf '%s\n' 'The server reads the file, which holds the list of peers that the operator wrote, and then it opens a connection to each of them, unless one is already open, and it writes the result to the log.' > doc.md
