package p

func f() { http.Error(w, "internal", http.StatusInternalServerError) }
