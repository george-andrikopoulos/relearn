if "*" in settings.origins:
    raise SystemExit("name the origins")
app.add_middleware(CORSMiddleware, allow_origins=settings.origins, allow_credentials=True)
