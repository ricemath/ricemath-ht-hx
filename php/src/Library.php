<?php

declare(strict_types=1);

namespace RiceMath\HtHx;

/** Load the C library and run calls on it. The generated class Hthx uses this class. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the places where the library may be, in the order of the search. */
    public static function places(): array
    {
        $file = match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_ht_hx_capi.dylib',
            'Windows' => 'ricemath_ht_hx_capi.dll',
            default => 'libricemath_ht_hx_capi.so',
        };
        $places = [];
        $env = getenv('RICEMATH_HT_HX_LIB');
        if ($env !== false && $env !== '') {
            $places[] = ['RICEMATH_HT_HX_LIB', $env];
        }
        $places[] = ['php/lib/', dirname(__DIR__) . '/lib/' . $file];
        $places[] = ['system search', $file];
        return $places;
    }

    /** Return the FFI object; load the library at the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::places() as [$label, $path]) {
            if ($label === 'php/lib/' && !is_file($path)) {
                $tried[] = $label . ' (' . $path . ' is absent)';
                continue;
            }
            try {
                self::$ffi = \FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (\FFI\Exception $error) {
                $tried[] = $label . ' (' . $path . ': ' . $error->getMessage() . ')';
            }
        }
        throw new HtHxException(ErrorKind::LIBRARY_NOT_FOUND, reason: 'tried ' . implode('; ', $tried));
    }

    /** Throw HtHxException when a status is not 0. */
    private static function check(int $status, \FFI\CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $set = (int) $detail->set;
        $text = static fn (\FFI\CData $chars, int $size): string =>
            explode("\0", \FFI::string($chars, $size), 2)[0];
        $position = ($status >> 8) - 1;
        throw new HtHxException(
            ErrorKind::fromCode($status & 255),
            $text($detail->field, 32),
            $position,
            $text($detail->reason, 128),
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }

    /** Make a measured number for the C call. */
    public static function measured(Measured $number, string $ctype): \FFI\CData
    {
        $data = self::ffi()->new($ctype);
        $data->value = $number->value;
        $data->std_dev = $number->stdDev;
        return $data;
    }

    /** Call a function with one number as output. */
    public static function scalar(string $name, string $ctype, array $args): float
    {
        return self::vector($name, $ctype, 1, $args)[0];
    }

    /** Call a function with an array of numbers as output. */
    public static function vector(string $name, string $ctype, int $count, array $args): array
    {
        $ffi = self::ffi();
        $out = $ffi->new($ctype . '[' . $count . ']');
        $detail = $ffi->new('rm_hx_error_detail');
        self::check($ffi->$name(...$args, ...[$out, \FFI::addr($detail)]), $detail);
        $values = [];
        for ($i = 0; $i < $count; $i++) {
            $values[] = (float) $out[$i];
        }
        return $values;
    }

    /** Call a function with a struct of numbers as output. */
    public static function struct(string $name, string $ctype, array $fields, array $args): array
    {
        $ffi = self::ffi();
        $out = $ffi->new($ctype);
        $detail = $ffi->new('rm_hx_error_detail');
        self::check($ffi->$name(...$args, ...[\FFI::addr($out), \FFI::addr($detail)]), $detail);
        return array_map(static fn (string $field): float => (float) $out->$field, $fields);
    }

    private static function uncertain(\FFI\CData $data): UncertainResult
    {
        $note = (int) $data->note;
        return new UncertainResult((float) $data->value, (float) $data->std_dev, $note, self::noteText($note));
    }

    private static function noteText(int $note): string
    {
        return self::text('rm_ht_hx_note_text', [$note]);
    }

    /** Call a function with measured outputs. */
    public static function measured_out(string $name, string $ctype, int $count, array $args): array
    {
        $ffi = self::ffi();
        $out = $ffi->new($ctype . '[' . $count . ']');
        $detail = $ffi->new('rm_hx_error_detail');
        self::check($ffi->$name(...$args, ...[$out, \FFI::addr($detail)]), $detail);
        $results = [];
        for ($i = 0; $i < $count; $i++) {
            $results[] = self::uncertain($out[$i]);
        }
        return $results;
    }

    /** Call a function with a struct of measured outputs. */
    public static function measured_struct(string $name, string $ctype, array $fields, array $args): array
    {
        $ffi = self::ffi();
        $out = $ffi->new($ctype);
        $detail = $ffi->new('rm_hx_error_detail');
        self::check($ffi->$name(...$args, ...[\FFI::addr($out), \FFI::addr($detail)]), $detail);
        return array_map(fn (string $field): UncertainResult => self::uncertain($out->$field), $fields);
    }

    /** Call a function that returns a static text. */
    public static function text(string $name, array $args): string
    {
        return \FFI::string(self::ffi()->$name(...$args));
    }

    private static function numbers(string $ctype, array $list, int $size, string $field): \FFI\CData
    {
        if (count($list) !== $size) {
            throw new HtHxException(
                ErrorKind::INVALID_INPUT,
                $field,
                -1,
                'must have ' . $size . ' numbers, found ' . count($list),
                $size,
                count($list),
            );
        }
        $data = self::ffi()->new($ctype . '[' . $size . ']');
        $i = 0;
        foreach ($list as $number) {
            $data[$i++] = (float) $number;
        }
        return $data;
    }

    /**
     * Call a Propagate function.
     *
     * @param array{int, int} $shape the number of real inputs and of outputs
     */
    public static function propagate(
        string $name,
        string $ctype,
        array $shape,
        array $lead,
        array $inputs,
        array $trail,
    ): Propagation {
        [$in, $outCount] = $shape;
        [$value, $stdDev, $corr] = $inputs;
        $ffi = self::ffi();
        $args = [
            ...$lead,
            self::numbers($ctype, $value, $in, 'value'),
            self::numbers($ctype, $stdDev, $in, 'std_dev'),
            $corr === null ? null : self::numbers($ctype, $corr, $in * $in, 'corr'),
            ...$trail,
        ];
        $outValue = $ffi->new($ctype . '[' . $outCount . ']');
        $outStd = $ffi->new($ctype . '[' . $outCount . ']');
        $outNote = $ffi->new('int32_t[' . $outCount . ']');
        $outGrad = $ffi->new($ctype . '[' . ($in * $outCount) . ']');
        $detail = $ffi->new('rm_hx_error_detail');
        self::check(
            $ffi->$name(...$args, ...[$outValue, $outStd, $outNote, $outGrad, \FFI::addr($detail)]),
            $detail,
        );
        $values = [];
        $stds = [];
        $notes = [];
        $rows = [];
        for ($o = 0; $o < $outCount; $o++) {
            $values[] = (float) $outValue[$o];
            $stds[] = (float) $outStd[$o];
            $notes[] = (int) $outNote[$o];
            $row = [];
            for ($i = 0; $i < $in; $i++) {
                $row[] = (float) $outGrad[$o * $in + $i];
            }
            $rows[] = $row;
        }
        return new Propagation($values, $stds, $notes, $rows);
    }
}
