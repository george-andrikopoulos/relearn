# run: vale --config $PACK/vale/.vale.ini --output line --minAlertLevel suggestion requirements.md
printf '%s\n' 'The client must send a version header. It sends one now.' > requirements.md
