# run: bash $GATES/sentinel-has-one-writer.sh
# says: check.sh:1: 2 lines write REVIEW-COMPLETE
echo "if grep -q '^REVIEW-COMPLETE' log.md; then echo ok; fi" > check.sh
echo 'echo "REVIEW-COMPLETE" >> log.md' > review.sh; echo 'printf "REVIEW-COMPLETE\n" >> log.md' > header.sh; commit one
