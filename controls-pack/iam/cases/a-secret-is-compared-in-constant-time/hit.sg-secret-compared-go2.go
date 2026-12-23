package a

func check(user User, given string) bool { return user.PasswordHash == given }
