me = jwt.decode(t, key, algorithms=['RS256'], audience='own', issuer=i)
