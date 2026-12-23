def hook():
    try:
        return work()
    except Exception as e:
        return {"message": "failed", "reference": log(e)}, 500
