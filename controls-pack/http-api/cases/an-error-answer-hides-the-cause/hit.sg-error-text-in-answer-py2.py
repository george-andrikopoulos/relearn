def hook():
    try:
        return work()
    except Exception as e:
        return {"message": "failed", "cause": str(e)}, 500
