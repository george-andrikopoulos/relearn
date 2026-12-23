package cases

import (
	"errors"
	"strings"
	"testing"

	"example.com/controls/held"
)

const valid = `{"id":9007199254740993,"age":0,"home":{"city":""},"tags":[{"k":"a"}]}`

func bad() map[string]string {
	return map[string]string{
		"a field is absent":         strings.Replace(valid, `"age":0,`, ``, 1),
		"a field is null":           strings.Replace(valid, `"age":0`, `"age":null`, 1),
		"a nested field is absent":  strings.Replace(valid, `"city":""`, ``, 1),
		"a field in a list is gone": strings.Replace(valid, `"k":"a"`, ``, 1),
		"a name is misspelt":        strings.Replace(valid, `"age"`, `"agee"`, 1),
		"a name is in another case": strings.Replace(valid, `"age"`, `"AGE"`, 1),
		"a name comes twice":        strings.Replace(valid, `"age":0`, `"age":0,"age":1`, 1),
		"a second value follows":    valid + `{}`,
		"Check refuses it":          strings.Replace(valid, `"age":0`, `"age":-1`, 1),
		"it is too long":            valid + strings.Repeat(" ", 1<<17),
	}
}

func TestHitDecode(t *testing.T) { // hit: test accepted although a field is absent
	for why, s := range bad() {
		if _, err := HitDecode(s); err == nil {
			t.Errorf("accepted although %s", why)
		}
	}
}

func TestCleanDecode(t *testing.T) {
	u, err := Decode(valid)
	if err != nil || u.ID != 9007199254740993 || u.Nick != nil {
		t.Fatal(u, err)
	}
	for why, s := range bad() {
		if _, err := Decode(s); err == nil {
			t.Errorf("accepted although %s", why)
		}
	}
	if _, err := held.Decode[map[string]any](strings.NewReader(`{"id":9007199254740993}`), 100); !errors.Is(err, held.ErrAnyField) {
		t.Error("a number may not become a float64:", err)
	}
	if _, err := held.Decode[struct{ V any }](strings.NewReader(`{}`), 100); !errors.Is(err, held.ErrAnyField) {
		t.Error(err)
	}
}
