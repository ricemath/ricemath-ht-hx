with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Floats with SPARK_Mode => Off, Pure is
   --  Floating arithmetic uses the elementary functions of the Ada runtime.
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := 3.14159265358979323846;
   Pi              : constant Real := Real (Pi_64);
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max_Value       : constant Real := Real'Last;
   Min_Positive    : constant Real := Real'Model_Small;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (X : Long_Float) return Real
   is (Real (X));
   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Abs_Value (X : Real) return Real
   is (abs X);
   function Minimum (X, Y : Real) return Real
   is (if X < Y then X else Y);
   function Maximum (X, Y : Real) return Real
   is (if X > Y then X else Y);
   function Is_Nan (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (X >= Real'First and X <= Real'Last);

   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Sqrt (X : Real) return Real renames Elementary.Sqrt;
   function Exp (X : Real) return Real renames Elementary.Exp;
   function Ln (X : Real) return Real renames Elementary.Log;
   function Exp_M1 (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
end Ricemath_Floats;
