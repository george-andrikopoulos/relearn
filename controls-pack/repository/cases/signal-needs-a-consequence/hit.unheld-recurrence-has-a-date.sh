# run: bash $GATES/unheld-recurrence-has-a-date.sh accepted 2026-12-23 < rules.tsv
# says: R:a: accepted until 2026-12-01, and that has passed
printf '#tag\thome\tcreated\torigin\tstatus\tcontrols\trecurrences\tlast_recurrence\nR:a\tglobal\t2026-01-01\tmined\tactive\t\t1\t2026-09-01\n' > rules.tsv
printf 'R:a\t2026-12-01\t2026-09-01\tno mechanical form\n' > accepted
