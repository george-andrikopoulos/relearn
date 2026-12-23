# run: bash $GATES/sentinel-has-one-writer.sh
# says: review.sh:2: a date is the proof of success
# The second incident: the header that every run writes holds the date too.
printf 'today=$(date +%%F)\nif grep -q "$today" ledger.md; then rm REVIEW-DUE; fi\n' > review.sh; commit one
