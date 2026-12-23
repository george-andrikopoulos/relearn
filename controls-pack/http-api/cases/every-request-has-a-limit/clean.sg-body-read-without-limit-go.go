package p

var b, _ = io.ReadAll(http.MaxBytesReader(w, r.Body, 1000))
var c, _ = io.ReadAll(resp.Body)
