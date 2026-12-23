<?php
if (!hash_equals(hash_hmac('sha256', $body, $key), $signature)) { throw new Denied(); }
if ($signature === null) { throw new Denied(); }
