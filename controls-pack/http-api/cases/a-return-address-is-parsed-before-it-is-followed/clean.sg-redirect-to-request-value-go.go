package p

func f() { http.Redirect(w, r, safeReturn(r.FormValue("next")), 302) }
