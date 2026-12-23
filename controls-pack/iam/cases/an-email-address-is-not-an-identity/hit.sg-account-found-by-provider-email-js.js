const u = await db.user.findUnique({ where: { email: profile.email } });
