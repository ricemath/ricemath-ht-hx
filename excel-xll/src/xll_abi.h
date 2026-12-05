/* 64-bit Windows Excel C API facts used by excel-xll. Not an SDK header.
 * Copyright (c) 2026 Kevin J. Rice */
#ifndef XLL_ABI_H
#define XLL_ABI_H
#if !defined(_WIN64)
#error "excel-xll is 64-bit Windows only"
#endif
#include <stddef.h>
#include <stdint.h>
typedef uint16_t XCHAR;
/* Documented 64-bit layout: the largest value member is the single-cell
 * reference (2-byte count, 2 bytes of alignment, 16-byte XLREF12 of four
 * int32 coordinates = 20). The union alignment is 8, so that rounds to 24.
 * xltype is a uint32 at offset 24. The struct alignment is 8, so 28 rounds
 * to 32. This file stores only num, str, err, w and array, and pads to 24.
 */
typedef struct xll_xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct {
            struct xll_xloper12 *lparray;
            int32_t rows;
            int32_t columns;
        } array;
        unsigned char pad[24];
    } val;
    uint32_t xltype;
} XLOPER12;
_Static_assert(sizeof(XLOPER12) == 32, "documented 64-bit XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "documented xltype offset");
_Static_assert(sizeof(XCHAR) == 2, "XCHAR is one UTF-16 code unit");
#define xltypeNum 0x0001u
#define xltypeStr 0x0002u
#define xltypeBool 0x0004u
#define xltypeRef 0x0008u
#define xltypeErr 0x0010u
#define xltypeFlow 0x0020u
#define xltypeMulti 0x0040u
#define xltypeMissing 0x0080u
#define xltypeNil 0x0100u
#define xltypeSRef 0x0400u
#define xltypeInt 0x0800u
#define xlbitXLFree 0x1000u
#define xlbitDLLFree 0x4000u
#define xltypeMask 0x0FFFu
#define xlerrNull 0
#define xlerrDiv0 7
#define xlerrValue 15
#define xlerrRef 23
#define xlerrName 29
#define xlerrNum 36
#define xlerrNA 42
#define xlretSuccess 0
#define xlretAbort 1
#define xlretInvXlfn 2
#define xlretInvCount 4
#define xlretInvXloper 8
#define xlretStackOvfl 16
#define xlretFailed 32
#define xlretUncalced 64
#define xlSpecial 0x4000
#define xlFree (0 | xlSpecial)
#define xlCoerce (2 | xlSpecial)
#define xlGetName (9 | xlSpecial)
#define xlfRegister 149
#define xlfUnregister 201
#endif
