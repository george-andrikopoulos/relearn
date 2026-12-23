package a

import "crypto/subtle"

func check(user User, given string) bool {
	return subtle.ConstantTimeCompare([]byte(user.PasswordHash), []byte(given)) == 1
}

func edited(user, oldUser User) bool { return user.Password != oldUser.Password }
