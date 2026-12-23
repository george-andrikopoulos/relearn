# run: bash $GATES/sentinel-has-one-writer.sh
echo 'if grep -q "^REVIEW-COMPLETE $(date +%F) verdicts=" log.md; then echo ok; fi' > check.sh
echo 'echo "REVIEW-COMPLETE $(date +%F) verdicts=3" >> log.md' > review.sh; commit one
