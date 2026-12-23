package a

func slash(w http.ResponseWriter, r *http.Request) {
	http.Redirect(w, r, oneSlashClean(r.URL.Path)+"/", http.StatusMovedPermanently)
}
