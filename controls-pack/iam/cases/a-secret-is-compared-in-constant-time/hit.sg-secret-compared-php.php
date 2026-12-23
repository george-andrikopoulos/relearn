<?php
if ($signature !== hash_hmac('sha256', $body, $key)) { throw new Denied(); }
