app.add_middleware(CORSMiddleware, allow_origins=ORIGINS, allow_credentials=True)
app.add_middleware(CORSMiddleware, allow_origins=['*'])
