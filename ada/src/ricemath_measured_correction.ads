with Ricemath_Ht_Hx;
with Ricemath_Correction;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain is new Ricemath_Correction (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Correction with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as Ricemath_Correction; one Measured per real input, then the exact count.
   --  The gradient is a numerical derivative. P has the range 0 to 1, R 0 to infinity.
   function Shell_Tube_Correction_Factor
     (P, R : Measured; Shell_Passes : Natural) return Measured_Result;
   function Shell_Tube_Correction_Factor
     (P, R : Measured; Shell_Passes : Natural; Corr : Correlation) return Measured_Result;
   function Shell_Tube_Max_P
     (R : Measured; Shell_Passes : Natural) return Measured_Result;
   function Shell_Tube_Max_P
     (R : Measured; Shell_Passes : Natural; Corr : Correlation) return Measured_Result;
end Ricemath_Measured_Correction;
