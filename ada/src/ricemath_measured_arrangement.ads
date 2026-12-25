with Ricemath_Ht_Hx;
with Ricemath_Correction;
with Ricemath_Lmtd;
with Ricemath_Rating;
with Ricemath_Measured;
with Ricemath_Measured_Diff;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Ht_Hx.Real_Types (Real);
   with package Plain_Correction is new Ricemath_Correction (Real, Types);
   with package Plain_Lmtd is new Ricemath_Lmtd (Real, Types);
   with package Plain_Rating is new Ricemath_Rating (Real, Types);
   with package Meas is new Ricemath_Measured (Real);
   with package Diff is new Ricemath_Measured_Diff (Real, Types, Meas);
package Ricemath_Measured_Arrangement with SPARK_Mode => Off, Pure is
   use Meas;
   --  Same names as the plain functions that take an Arrangement; one Measured per real input
   --  in the order of the plain function. The value has the bits of the plain result.
   --  The gradient is a numerical derivative (see Ricemath_Measured_Diff).
   --  P and Cr have the ranges 0 to 1 and 0 to infinity as in the plain call; temperatures
   --  have no range. Nominal +/- 2 std_dev outside a range gives Near_Limit.
   function Correction_Factor
     (A : Ricemath_Ht_Hx.Arrangement; P, R : Measured) return Measured_Result;
   function Correction_Factor
     (A : Ricemath_Ht_Hx.Arrangement; P, R : Measured; Corr : Correlation)
      return Measured_Result;
   function Mean_Temperature_Difference
     (A                                          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured)
      return Measured_Result;
   function Mean_Temperature_Difference
     (A                                          : Ricemath_Ht_Hx.Arrangement;
      T_Hot_In, T_Hot_Out, T_Cold_In, T_Cold_Out : Measured;
      Corr                                       : Correlation)
      return Measured_Result;
   function Effectiveness
     (Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Measured) return Measured_Result;
   function Effectiveness
     (Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Measured; Corr : Correlation)
      return Measured_Result;
end Ricemath_Measured_Arrangement;
