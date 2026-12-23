# run: bash $GATES/added-line-patterns.sh
# says: no-sentinel-constant [R:no-sentinel-values]
printf 'const NO_PARENT_INDEX: u32 = u32::MAX;\n' > a.rs; printf 'const InvalidStreamID = -1\n' > a.go; commit one
