package a

func find(q string) Cond { return Like{"name", "%" + q + "%"} }
