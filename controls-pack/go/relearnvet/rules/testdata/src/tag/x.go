package tag

type T struct {
	A int `json:"omitempty"`   // want `names the field "omitempty"`
	B int `json:"b,omitemtpy"` // want `no option "omitemtpy"`
	C int `json:"c,omitempty"`
	D int `json:",omitzero"`
	E int `json:"-"`
	F int `xml:"omitempty"`
}
