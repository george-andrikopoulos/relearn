# run: bash $GATES/added-line-patterns.sh
printf 'echo "Binary: $target_dir/release/app"\nrm -rf target/debug/incremental\n' > build.sh; commit one
