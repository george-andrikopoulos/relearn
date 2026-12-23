# run: bash $GATES/added-line-patterns.sh
printf 'const NONE: Flags = 0;\nlet parent: Option<u32> = None;\nconst UNKNOWN: u32 = u32::MAX; // sentinel: the file format of 1998\n' > a.rs; commit one
