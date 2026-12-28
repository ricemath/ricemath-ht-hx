<?php

declare(strict_types=1);

// Given no library at any place, when a call runs, then the exception names what was tried.
require __DIR__ . '/bootstrap.php';

use RiceMath\HtHx\ErrorKind;
use RiceMath\HtHx\HtHxException;
use RiceMath\HtHx\Library;

putenv('RICEMATH_HT_HX_LIB=/nonexistent/libricemath_ht_hx_capi.so');
$places = Library::places();
check($places[0][0] === 'RICEMATH_HT_HX_LIB', 'the variable comes first');
check($places[1][0] === 'php/lib/', 'php/lib/ comes second');
check($places[count($places) - 1][0] === 'system search', 'the system search comes last');
try {
    Library::ffi();
    check(false, 'a library was found');
} catch (HtHxException $error) {
    check($error->kind === ErrorKind::LIBRARY_NOT_FOUND, 'kind');
    foreach (['RICEMATH_HT_HX_LIB', '/nonexistent/', 'php/lib/', 'system search'] as $part) {
        check(str_contains($error->getMessage(), $part), "the message names $part");
    }
}
echo "loader: ok\n";
