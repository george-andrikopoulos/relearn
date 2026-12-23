def finish(answer):
    return verify_authentication_response(credential=answer, expected_challenge=c, require_user_verification=False)
