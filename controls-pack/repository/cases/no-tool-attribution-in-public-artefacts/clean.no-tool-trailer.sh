# run: bash $GATES/no-tool-trailer.sh HEAD~1
commit one; commit $'fix the Claude settings, which add trailers\n\nCo-Authored-By: A Person <p@example.invalid>' # allow:attribution, the case itself
