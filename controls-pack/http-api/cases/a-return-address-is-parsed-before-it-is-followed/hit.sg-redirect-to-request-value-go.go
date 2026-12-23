package p

func f() { http.Redirect(w, r, r.FormValue("next"), 302) }
