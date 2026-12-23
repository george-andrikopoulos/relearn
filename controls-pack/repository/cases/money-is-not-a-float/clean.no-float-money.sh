# run: bash $GATES/added-line-patterns.sh
printf 'type Order struct {\n\tTotalPriceCents int64\n\tBalanceRatio float64 // not-money: a share\n}\n' > a.go; echo '  private BigDecimal balance;' > A.java; commit one
