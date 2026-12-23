# run: bash $GATES/flag-beside-its-option.sh
# says: Conn holds has_error beside error
echo 'struct Conn { has_error: bool, error: Option<String> }' > a.rs; commit one
