package p

func f() { w.Header().Set("Access-Control-Allow-Origin", known(r.Header.Get("Origin"))) }
