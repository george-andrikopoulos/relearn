package a

func create(w http.ResponseWriter, r *http.Request) {
	var v Item
	_ = json.NewDecoder(r.Body).Decode(&v)
}
